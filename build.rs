fn main() {
    // Tell Cargo to rerun this build script if the migrations directory changes
    println!("cargo:rerun-if-changed=migrations/");
    
    // For now, we'll skip SQLx compile-time checks since we don't have a database connection
    // In production, you would run: cargo sqlx prepare
}
