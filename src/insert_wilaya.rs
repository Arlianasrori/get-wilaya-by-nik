use reqwest::Client;
use serde::Deserialize;
use sqlx::sqlite::SqlitePool;

#[derive(Debug, Deserialize)]
struct Region {
    code: String,
    name: String,
}

async fn fetch_json(url: &str, client: &Client) -> Result<Vec<Region>, reqwest::Error> {
    let resp = client.get(url).send().await?.json::<serde_json::Value>().await?;
    let regions = resp["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| Region {
            code: r["code"].as_str().unwrap().to_string(),
            name: r["name"].as_str().unwrap().to_string(),
        })
        .collect();
    Ok(regions)
}

async fn insert_regions(pool: &SqlitePool, table: &str, regions: &[Region], parent_code: Option<&str>) -> sqlx::Result<()> {
    sqlx::query("CREATE TABLE IF NOT EXISTS wilaya (code TEXT PRIMARY KEY, name TEXT NOT NULL)").execute(pool).await?;

    for region in regions {
        match table {
            "provinces" => {
                sqlx::query("INSERT OR REPLACE INTO wilaya (code, name) VALUES (?, ?)")
                    .bind(&region.code)
                    .bind(&region.name)
                    .execute(pool)
                    .await?;
            }
            "regencies" => {
                sqlx::query("INSERT OR REPLACE INTO wilaya (code, name) VALUES (?, ?)")
                    .bind(&region.code)
                    .bind(&region.name)
                    // .bind(parent_code.unwrap())
                    .execute(pool)
                    .await?;
            }
            "districts" => {
                sqlx::query("INSERT OR REPLACE INTO wilaya (code, name) VALUES (?, ?)")
                    .bind(&region.code)
                    .bind(&region.name)
                    // .bind(parent_code.unwrap())
                    .execute(pool)
                    .await?;
            }
            _ => {}
        }
    }
    Ok(())
}

pub async fn insert_all_wilaya(pool : &SqlitePool) {
    println!("hay");
    let client = reqwest::Client::new();
    // 1. Provinces
    let provinces = fetch_json("https://wilayah.id/api/provinces.json", &client).await.expect("failed insert provinsi");
    insert_regions(&pool, "provinces", &provinces, None).await.expect("failed insert provinsi");

    println!("province {}",provinces.len());

    // 2. Regencies per province
    for province in &provinces {
        let url = format!("https://wilayah.id/api/regencies/{}.json", province.code);
        let regencies = fetch_json(&url, &client).await.expect("failed fetch kabupaten");
        insert_regions(&pool, "regencies", &regencies, Some(&province.code)).await.expect("failed insert kabupaten");

        println!("regency {}",regencies.len());

        // 3. Districts per regency
        for regency in &regencies {
            let url = format!("https://wilayah.id/api/districts/{}.json", regency.code);
            let districts = fetch_json(&url, &client).await.expect("failed fecth kecamatan");
            insert_regions(&pool, "districts", &districts, Some(&regency.code)).await.expect("failed insert kecamatan");

            println!("districs {}",districts.len());
        }
    }

    println!("Data wilayah berhasil diimport!");
}