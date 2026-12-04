use crate::{cmd::collect::test_setup::db_from_dir, db::MantraPool};

mod indirect_states;
mod replacements;
mod states;

#[sqlx::test]
async fn detect_hierarchy_cycles(pool: MantraPool) {
    let dir = "hierarchy_cycle";
    let db_res = db_from_dir!(pool, dir);

    let Err(db_err) = db_res else {
        panic!("Failed to detect requirement cycle")
    };

    for err in db_err.chain() {
        if err.to_string() == "Requirement cycle detected!" {
            return;
        }
    }
    panic!("Failed to detect requirement cycle");
}

#[sqlx::test]
async fn detect_indirect_hierarchy_cycles(pool: MantraPool) {
    let dir = "indirect_hierarchy_cycle";
    let db_res = db_from_dir!(pool, dir);

    let Err(db_err) = db_res else {
        panic!("Failed to detect requirement cycle")
    };

    for err in db_err.chain() {
        if err.to_string() == "Requirement cycle detected!" {
            return;
        }
    }
    panic!("Failed to detect requirement cycle");
}
