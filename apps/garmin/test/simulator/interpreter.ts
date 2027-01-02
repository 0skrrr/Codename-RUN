import type { mctree } from "@markw65/prettier-plugin-monkeyc";
import { builtInMethod } from "./builtInMethods.ts";
import {
  asNumber,
  asString,
  Decimal,
  Dictionary,
  MonkeyCError,
  type NativeFunction,
  type Value,
} from "./values.ts";

const BACKGROUND_ANNOTATION = "background";
const LANG_TYPES: Record<string, (value: Value) => boolean> = {
  Boolean: (value) => typeof value === "boolean",
  Dictionary: (value) => value instanceof Dictionary,
  Number: (value) => typeof value === "number",
  String: (value) => typeof value === "string",
};

type Node = mctree.Node;
type FunctionNode = mctree.FunctionDeclaration;
type UnaryNode = Extract<Node, { type: "UnaryExpression" }>;
type BinaryNode = Extract<Node, { type: "BinaryExpression" }>;
type NativeObject = Record<string, Value>;
type Flow = { kind: "return"; value: Value } | { kind: "break" } | { kind: "continue" } | undefined;

class Members {
  readonly name: string;
  readonly parent: Members | null;
  readonly isBackground: boolean;
  readonly values = new Map<string, Value>();

  constructor(name: string, parent: Members | null, isBackground: boolean) {
    this.name = name;
    this.parent = parent;
    this.isBackground = isBackground;
  }
}

class MonkeyCClass extends Members {
  readonly fields: mctree.VariableDeclarator[] = [];
  readonly methods = new Map<string, FunctionNode>();
  superClass: Value = null;
}

export class Instance {
  readonly monkeyCClass: MonkeyCClass;
  readonly fields = new Map<string, Value>();

  constructor(monkeyCClass: MonkeyCClass) {
    this.monkeyCClass = monkeyCClass;
  }
}

class Scope {
  readonly self: Instance | null;
  readonly home: Members;
  readonly locals = new Map<string, Value>();

  constructor(self: Instance | null, home: Members) {
    this.self = self;
    this.home = home;
  }
}

export class Interpreter {
  isInBackground = false;
  private readonly toybox: NativeObject;
  private readonly globals = new Members("globals", null, true);

  constructor(programs: readonly mctree.Program[], toybox: NativeObject) {
    this.toybox = toybox;
    for (const program of programs) this.registerAll(program.body, this.globals, false);
    this.forEachClass(this.globals, (declared) => this.linkSuperClass(declared));
  }

  create(className: string, ...values: Value[]): Value {
    return this.instantiate(this.globals.values.get(className) as MonkeyCClass, values);
  }

  call(target: Value, name: string, ...values: Value[]): Value {
    const method = this.member(target, name);
    if (typeof method !== "function") throw new MonkeyCError(`${name} is not a method`);
    return (method as NativeFunction)(...values);
  }

  responds(target: Value, name: string): boolean {
    return target instanceof Instance && this.findMethod(target.monkeyCClass, name) !== undefined;
  }

  private registerAll(nodes: readonly Node[], owner: Members, isBackground: boolean): void {
    for (const node of nodes) this.register(node, owner, isBackground);
  }

  private register(node: Node, owner: Members, inherited: boolean): void {
    const isBackground = inherited || hasBackgroundAnnotation(node);
    switch (node.type) {
      case "ClassElement":
        return this.register(node.item, owner, inherited);
      case "ModuleDeclaration": {
        const declared = new Members(node.id.name, owner, isBackground);
        owner.values.set(node.id.name, declared);
        return this.registerAll(node.body.body, declared, isBackground);
      }
      case "ClassDeclaration": {
        const declared = new MonkeyCClass(node.id.name, owner, isBackground);
        owner.values.set(node.id.name, declared);
        this.superClassNames.set(declared, node.superClass ?? null);
        return this.registerAll(node.body.body, declared, isBackground);
      }
      case "FunctionDeclaration":
        return this.registerFunction(node, owner);
      case "VariableDeclaration":
        return this.registerVariables(node, owner);
      case "EnumDeclaration":
        return this.registerEnum(node, owner);
      case "ImportModule":
      case "TypedefDeclaration":
        return;
      default:
        throw new MonkeyCError(`Unsupported declaration ${node.type}`);
    }
  }

  private readonly superClassNames = new Map<MonkeyCClass, Node | null>();

  private linkSuperClass(declared: MonkeyCClass): void {
    const name = this.superClassNames.get(declared);
    if (name) declared.superClass = this.evaluate(name, new Scope(null, declared.parent!));
  }

  private forEachClass(owner: Members, visit: (declared: MonkeyCClass) => void): void {
    for (const value of owner.values.values()) {
      if (!(value instanceof Members)) continue;
      if (value instanceof MonkeyCClass) visit(value);
      this.forEachClass(value, visit);
    }
  }

  private registerFunction(node: FunctionNode, owner: Members): void {
    if (owner instanceof MonkeyCClass && !node.attrs?.access?.includes("static")) {
      owner.methods.set(node.id.name, node);
    } else {
      owner.values.set(node.id.name, this.bind(node, null, owner));
    }
  }

  private registerVariables(node: mctree.VariableDeclaration, owner: Members): void {
    for (const declarator of node.declarations) {
      if (owner instanceof MonkeyCClass && !node.attrs?.access?.includes("static")) {
        owner.fields.push(declarator);
      } else {
        const value = declarator.init ? this.evaluate(declarator.init, new Scope(null, owner)) : null;
        owner.values.set(nameOf(declarator.id), value);
      }
    }
  }

  private registerEnum(node: mctree.EnumDeclaration, owner: Members): void {
    let next = 0;
    for (const member of node.body.members) {
      if (member.type === "EnumStringMember") {
        next = asNumber(this.evaluate(member.init, new Scope(null, owner)));
      }
      owner.values.set(member.type === "Identifier" ? member.name : member.id.name, next);
      next += 1;
    }
  }

  private instantiate(type: Value, values: Value[]): Value {
    if (typeof type === "function") return new (type as unknown as new (...values: Value[]) => object)(...values);
    if (!(type instanceof MonkeyCClass)) throw new MonkeyCError("Only classes can be created");
    this.assertReachable(type);
    const instance = new Instance(type);
    this.initializeFields(instance, type);
    const initializer = this.findMethod(type, "initialize");
    if (initializer) this.bind(initializer.node, instance, initializer.owner)(...values);
    return instance;
  }

  private initializeFields(instance: Instance, type: MonkeyCClass): void {
    if (type.superClass instanceof MonkeyCClass) this.initializeFields(instance, type.superClass);
    for (const field of type.fields) {
      const value = field.init ? this.evaluate(field.init, new Scope(instance, type)) : null;
      instance.fields.set(nameOf(field.id), value);
    }
  }

  private findMethod(type: MonkeyCClass, name: string): { node: FunctionNode; owner: MonkeyCClass } | undefined {
    const node = type.methods.get(name);
    if (node) return { node, owner: type };
    return type.superClass instanceof MonkeyCClass ? this.findMethod(type.superClass, name) : undefined;
  }

  private bind(node: FunctionNode, self: Instance | null, owner: Members): NativeFunction {
    return (...values) => {
      this.assertReachable(owner);
      if (values.length !== node.params.length) {
        throw new MonkeyCError(`${owner.name}.${node.id.name} got ${values.length} values`);
      }
      const scope = new Scope(self, owner);
      node.params.forEach((parameter, index) => scope.locals.set(nameOf(parameter), values[index]!));
      const flow = this.execute(node.body!, scope);
      return flow?.kind === "return" ? flow.value : null;
    };
  }

  private assertReachable(members: Members): void {
    if (this.isInBackground && !members.isBackground) {
      throw new MonkeyCError(`${members.name} is not available in the background`);
    }
  }

  private execute(node: Node, scope: Scope): Flow {
    switch (node.type) {
      case "BlockStatement":
        return this.executeAll(node.body, scope);
      case "ExpressionStatement":
        this.evaluate(node.expression, scope);
        return undefined;
      case "VariableDeclaration":
        for (const { id, init } of node.declarations) {
          scope.locals.set(nameOf(id), init ? this.evaluate(init, scope) : null);
        }
        return undefined;
      case "ReturnStatement":
        return { kind: "return", value: node.argument ? this.evaluate(node.argument, scope) : null };
      case "BreakStatement":
        return { kind: "break" };
      case "ContinueStatement":
        return { kind: "continue" };
      case "IfStatement":
        if (this.isTrue(node.test, scope)) return this.execute(node.consequent, scope);
        return node.alternate ? this.execute(node.alternate, scope) : undefined;
      case "WhileStatement":
        return this.loop(node.test, null, node.body, scope);
      case "ForStatement":
        if (node.init) this.execute(asStatement(node.init), scope);
        return this.loop(node.test!, node.update ?? null, node.body, scope);
      case "SwitchStatement":
        return this.executeSwitch(node, scope);
      case "TryStatement":
        return this.executeTry(node, scope);
      default:
        throw new MonkeyCError(`Unsupported statement ${node.type}`);
    }
  }

  private executeAll(nodes: readonly Node[], scope: Scope): Flow {
    for (const node of nodes) {
      const flow = this.execute(node, scope);
      if (flow) return flow;
    }
    return undefined;
  }

  private loop(test: Node, update: Node | null, body: Node, scope: Scope): Flow {
    while (this.isTrue(test, scope)) {
      const flow = this.execute(body, scope);
      if (flow?.kind === "return") return flow;
      if (flow?.kind === "break") return undefined;
      if (update) this.evaluate(update, scope);
    }
    return undefined;
  }

  private executeSwitch(node: mctree.SwitchStatement, scope: Scope): Flow {
    const value = this.evaluate(node.discriminant, scope);
    const matches = ({ test }: mctree.SwitchCase) => test && this.evaluate(test, scope) === value;
    let start = node.cases.findIndex(matches);
    if (start < 0) start = node.cases.findIndex(({ test }) => !test);
    if (start < 0) return undefined;
    const flow = this.executeAll(node.cases.slice(start).flatMap((entry) => entry.consequent), scope);
    return flow?.kind === "break" ? undefined : flow;
  }

  private executeTry(node: mctree.TryStatement, scope: Scope): Flow {
    try {
      return this.execute(node.block, scope);
    } catch (error) {
      const handler = node.handler;
      if (handler?.type !== "CatchClause" || handler.param?.type !== "BinaryExpression") throw error;
      const type = this.evaluate(handler.param.right, scope);
      if (typeof type !== "function" || !(error instanceof type)) throw error;
      return this.execute(handler.body, scope);
    }
  }

  private isTrue(node: Node, scope: Scope): boolean {
    const value = this.evaluate(node, scope);
    if (typeof value !== "boolean") throw new MonkeyCError("A condition must be a Boolean");
    return value;
  }

  private evaluate(node: Node, scope: Scope): Value {
    switch (node.type) {
      case "Literal":
        return literal(node);
      case "Identifier":
        return this.lookUp(node.name, scope);
      case "ThisExpression":
        return scope.self;
      case "ParenthesizedExpression":
        return this.evaluate(node.expression, scope);
      case "ArrayExpression":
        return this.evaluateArray(node, scope);
      case "SizedArrayExpression": {
        const size = asNumber(this.evaluate(node.size, scope));
        return node.byte ? new Uint8Array(size) : new Array<Value>(size).fill(null);
      }
      case "ObjectExpression":
        return new Dictionary(
          node.properties.map(({ key, value }) => [this.evaluate(key, scope), this.evaluate(value, scope)] as const),
        );
      case "ConditionalExpression":
        return this.evaluate(this.isTrue(node.test, scope) ? node.consequent : node.alternate, scope);
      case "LogicalExpression":
        return this.isTrue(node.left, scope) === (node.operator === "||" || node.operator === "or")
          ? node.operator === "||" || node.operator === "or"
          : this.isTrue(node.right, scope);
      case "UnaryExpression":
        return this.evaluateUnary(node, scope);
      case "BinaryExpression":
        return this.evaluateBinary(node, scope);
      case "AssignmentExpression":
        return this.evaluateAssignment(node, scope);
      case "UpdateExpression": {
        const before = this.evaluate(node.argument, scope);
        this.assign(node.argument, calculate(node.operator === "++" ? "+" : "-", before, 1), scope);
        return before;
      }
      case "MemberExpression":
        return node.computed
          ? element(this.evaluate(node.object, scope), this.evaluate(node.property, scope))
          : this.member(this.evaluate(node.object, scope), nameOf(node.property));
      case "NewExpression":
        return this.instantiate(this.evaluate(node.callee, scope), this.evaluateAll(node.arguments, scope));
      case "CallExpression":
        return this.evaluateCall(node, scope);
      default:
        throw new MonkeyCError(`Unsupported expression ${node.type}`);
    }
  }

  private evaluateAll(nodes: readonly Node[], scope: Scope): Value[] {
    return nodes.map((node) => this.evaluate(node, scope));
  }

  private evaluateArray(node: mctree.ArrayExpression, scope: Scope): Value {
    const values = this.evaluateAll(node.elements, scope);
    return node.byte ? Uint8Array.from(values.map(asNumber)) : values;
  }

  private evaluateUnary(node: UnaryNode, scope: Scope): Value {
    if (node.operator === ":") return Symbol.for(nameOf(node.argument));
    const value = this.evaluate(node.argument, scope);
    if (node.operator === "!") return !value;
    if (node.operator === "-") return calculate("-", 0, value);
    throw new MonkeyCError(`Unsupported operator ${node.operator}`);
  }

  private evaluateBinary(node: BinaryNode, scope: Scope): Value {
    const operator: string = node.operator;
    if (operator === "as") return this.evaluate(node.left, scope);
    if (operator === "instanceof") return this.isInstance(this.evaluate(node.left, scope), node.right, scope);
    const left = this.evaluate(node.left, scope);
    const right = this.evaluate(node.right, scope);
    if (operator === "has") return Symbol.keyFor(right as symbol)! in (left as NativeObject);
    return calculate(operator, left, right);
  }

  private isInstance(value: Value, typeName: Node, scope: Scope): boolean {
    const isLangType = LANG_TYPES[nameOf(typeName.type === "MemberExpression" ? typeName.property : typeName)];
    if (isLangType) return isLangType(value);
    const type = this.evaluate(typeName, scope);
    return typeof type === "function" && value instanceof type;
  }

  private evaluateAssignment(node: mctree.AssignmentExpression, scope: Scope): Value {
    const right = this.evaluate(node.right, scope);
    const value =
      node.operator === "=" ? right : calculate(node.operator.slice(0, -1), this.evaluate(node.left, scope), right);
    this.assign(node.left, value, scope);
    return value;
  }

  private assign(target: Node, value: Value, scope: Scope): void {
    if (target.type === "MemberExpression") {
      if (!target.computed) throw new MonkeyCError("Assigning to another object is not supported");
      setElement(this.evaluate(target.object, scope), this.evaluate(target.property, scope), value);
      return;
    }
    const name = nameOf(target);
    const owners = [scope.locals, scope.self?.fields, ...enclosing(scope.home).map(({ values }) => values)];
    const owner = owners.find((values) => values?.has(name));
    if (!owner) throw new MonkeyCError(`Symbol not found: ${name}`);
    owner.set(name, value);
  }

  private evaluateCall(node: mctree.SimpleCallExpression, scope: Scope): Value {
    const values = this.evaluateAll(node.arguments, scope);
    const callee = node.callee;
    if (callee.type === "MemberExpression" && nameOf(callee.property) === "initialize") {
      return this.initializeSuperClass(this.evaluate(callee.object, scope), scope, values);
    }
    const method = this.evaluate(callee, scope);
    if (typeof method !== "function") throw new MonkeyCError("Only methods can be called");
    return (method as NativeFunction)(...values);
  }

  private initializeSuperClass(superClass: Value, scope: Scope, values: Value[]): Value {
    if (!(superClass instanceof MonkeyCClass)) return null;
    const initializer = this.findMethod(superClass, "initialize");
    return initializer ? this.bind(initializer.node, scope.self, initializer.owner)(...values) : null;
  }

  private lookUp(name: string, scope: Scope): Value {
    if (scope.locals.has(name)) return scope.locals.get(name)!;
    if (scope.self) {
      const value = this.ownMember(scope.self, name);
      if (value !== undefined) return value;
    }
    const owner = enclosing(scope.home).find(({ values }) => values.has(name));
    if (owner) return owner.values.get(name)!;
    return this.lookUpNative(name);
  }

  private lookUpNative(name: string): Value {
    if (name === "Toybox") return this.toybox;
    if (name in this.toybox) return this.toybox[name]!;
    for (const module of Object.values(this.toybox)) {
      const value = (module as NativeObject)[name];
      if (value !== undefined) return value;
    }
    throw new MonkeyCError(`Symbol not found: ${name}`);
  }

  private ownMember(self: Instance, name: string): Value | undefined {
    if (self.fields.has(name)) return self.fields.get(name);
    if (name === "method") return (symbol) => this.member(self, Symbol.keyFor(symbol as symbol)!);
    const method = this.findMethod(self.monkeyCClass, name);
    return method && this.bind(method.node, self, method.owner);
  }

  private member(target: Value, name: string): Value {
    if (target instanceof Members) {
      this.assertReachable(target);
      const value = target.values.get(name);
      if (value !== undefined) return value;
    } else if (target instanceof Instance) {
      const value = this.ownMember(target, name);
      if (value !== undefined) return value;
    } else if (target !== null) {
      const method = builtInMethod(target, name);
      if (method) return method;
      const value = (target as NativeObject)[name];
      if (typeof value === "function" && !isClass(value)) return value.bind(target);
      if (value !== undefined) return value;
    }
    throw new MonkeyCError(`Symbol not found: ${name}`);
  }
}

function hasBackgroundAnnotation(node: Node): boolean {
  const attributes = "attrs" in node ? node.attrs?.attributes?.elements : undefined;
  return attributes?.some((entry) => entry.type === "UnaryExpression" && nameOf(entry.argument) === BACKGROUND_ANNOTATION) ?? false;
}

function enclosing(members: Members): Members[] {
  return members.parent ? [members, ...enclosing(members.parent)] : [members];
}

function isClass(value: object): boolean {
  return Function.prototype.toString.call(value).startsWith("class");
}

function asStatement(node: mctree.VariableDeclaration | mctree.Expression): Node {
  return node.type === "VariableDeclaration" ? node : { type: "ExpressionStatement", expression: node };
}

function nameOf(node: Node): string {
  if (node.type === "Identifier") return node.name;
  if (node.type === "BinaryExpression") return nameOf(node.left);
  throw new MonkeyCError(`${node.type} has no name`);
}

function literal({ value, raw }: mctree.Literal): Value {
  if (typeof value !== "number") return value as Value;
  return /^0x/i.test(raw) || /^\d+$/.test(raw) ? value : new Decimal(value);
}

function element(target: Value, key: Value): Value {
  if (target instanceof Dictionary) return target.get(key);
  const value = (target as Value[])[asNumber(key)];
  if (value === undefined) throw new MonkeyCError("Array out of bounds");
  return value;
}

function setElement(target: Value, key: Value, value: Value): void {
  if (target instanceof Dictionary) {
    target.entries.set(key, value);
    return;
  }
  const list = target as Value[] | Uint8Array;
  const index = asNumber(key);
  if (index < 0 || index >= list.length) throw new MonkeyCError("Array out of bounds");
  if (list instanceof Uint8Array && (asNumber(value) < 0 || asNumber(value) > 255)) {
    throw new MonkeyCError(`${String(value)} does not fit in a byte`);
  }
  list[index] = value as never;
}

function calculate(operator: string, left: Value, right: Value): Value {
  if (operator === "==") return plain(left) === plain(right);
  if (operator === "!=") return plain(left) !== plain(right);
  if (operator === "+" && (typeof left === "string" || typeof right === "string")) {
    return asText(left) + asText(right);
  }
  const result = calculateNumbers(operator, asNumber(left), asNumber(right));
  if (typeof result === "boolean") return result;
  const isDecimal = left instanceof Decimal || right instanceof Decimal;
  return isDecimal ? new Decimal(result) : Math.trunc(result) | 0;
}

function calculateNumbers(operator: string, left: number, right: number): number | boolean {
  switch (operator) {
    case "+": return left + right;
    case "-": return left - right;
    case "*": return left * right;
    case "/": return left / right;
    case "%": return left % right;
    case "&": return left & right;
    case "|": return left | right;
    case ">>": return left >> right;
    case "<": return left < right;
    case "<=": return left <= right;
    case ">": return left > right;
    case ">=": return left >= right;
    default: throw new MonkeyCError(`Unsupported operator ${operator}`);
  }
}

function plain(value: Value): Value {
  return value instanceof Decimal ? value.value : value;
}

function asText(value: Value): string {
  return typeof value === "string" ? asString(value) : String(plain(value));
}
