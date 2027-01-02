use super::{lock, mark_changed, rules};
use crate::{
    features::{players, scoring, territory, trade_routes},
    shared::{api_error::ApiError, database::Database},
};

pub async fn advance(database: &Database) -> Result<(), ApiError> {
    let pool = database.pool().await?;
    let mut transaction = pool.begin().await?;
    let rules = rules(&mut transaction).await?;
    lock(&mut transaction).await?;
    players::settle_ended_holidays(&mut transaction, rules.fading.days).await?;
    let has_faded = territory::fade(&mut transaction, &rules).await?;
    if has_faded {
        mark_changed(&mut transaction).await?;
    }
    trade_routes::fade(&mut transaction, &rules.trade).await?;
    trade_routes::deliver_arrived(&mut transaction, &rules.trade).await?;
    trade_routes::produce_goods(&mut transaction, &rules).await?;
    players::forget_old_attempts(&mut *transaction).await?;
    transaction.commit().await?;
    scoring::score_waiting(pool).await
}
