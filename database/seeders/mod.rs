use laravel::db::seeder;
use laravel::model::create;
use laravel::time::{Timestamp, ToSpan};
use laravel_404to301::Redirect;
use laravel_bouncer::{Bouncer, Entity};
use laravel_laratrust::integration::DbLaratrust;
use laravel_sqids::EncodedModel;

use crate::models::{Post, User};

/// How many generated posts the seeder spreads over the last six months, for the insights chart.
pub const GENERATED_POSTS: usize = 48;

/// The demo users, posts over the last six months, the roles and abilities of the access page and the redirect rule
/// that points an old URL at the first post.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let [ada, baris, cem] = users().await?;

    let first = create!(Post {
        title: "Çalışma Şekli",
        body: "<p>Bu yazı <strong>laravel-slug</strong> ile Türkçe başlıktan üretilen bir slug taşır.</p>\
               <script>alert('removed by laravel-purifier')</script>",
        user_id: ada.id,
    })
    .await?;

    create!(Post {
        title: "İstanbul'da Çarşı, Şeker ve Öğüt",
        body: "<p>Adresteki kimlik <em>laravel-sqids</em> ile kodlanır.</p>",
        user_id: baris.id,
    })
    .await?;

    create!(Post {
        title: "Ğüzel Günler, Işıklı Yollar",
        body: "<p>Breadcrumbs and JSON-LD come from <code>laravel-breadcrumbs</code>.</p>",
        user_id: cem.id,
    })
    .await?;

    generated_posts(&[&ada, &baris, &cem]).await?;

    create!(Redirect {
        from_url: "/old-post",
        to_url: format!("/posts/{}", first.encoded_id().await?),
        redirect_code: 301_u16,
        note: "Seeded by the demo: the old URL of the first post",
    })
    .await?;

    bouncer_rules(&ada, &baris, &cem).await?;
    laratrust_rules(&ada, &baris, &cem).await?;

    Ok(())
}

async fn users() -> laravel::Result<[User; 3]> {
    Ok([
        create!(User {
            name: "Ada Lovelace",
            email: "ada@example.com"
        })
        .await?,
        create!(User {
            name: "Barış Manço",
            email: "baris@example.com"
        })
        .await?,
        create!(User {
            name: "Cem Karaca",
            email: "cem@example.com"
        })
        .await?,
    ])
}

/// Posts on irregular days over the last six months, so every month and many days have a few.
async fn generated_posts(authors: &[&User]) -> laravel::Result<()> {
    const TOPICS: &[&str] = &[
        "Kargo takibi",
        "Ödeme sayfası",
        "Rol ve izinler",
        "İki adımlı doğrulama",
        "GraphQL sorguları",
        "Önbellek ayarları",
        "Sürüm geçmişi",
        "Tarayıcı tespiti",
    ];

    let now = Timestamp::now();

    for index in 0..GENERATED_POSTS {
        let days_ago = i64::try_from(index * 180 / GENERATED_POSTS + index % 3).unwrap_or_default();
        let created_at = now.checked_sub((days_ago * 24 + 3).hours())?;
        let author = authors[index % authors.len()];
        let topic = TOPICS[index % TOPICS.len()];

        create!(Post {
            title: format!("{topic}: not {}", index + 1),
            body: format!("<p>{topic} üzerine kısa bir demo yazısı.</p>"),
            user_id: author.id,
            created_at,
            updated_at: created_at,
        })
        .await?;
    }

    Ok(())
}

/// laravel-bouncer: Ada is an admin who may do everything, Barış an editor of every post, Cem may only edit his own
/// posts and is explicitly forbidden to delete any.
async fn bouncer_rules(ada: &User, baris: &User, cem: &User) -> laravel::Result<()> {
    let bouncer = laravel::resolve::<Bouncer>().await?;
    let posts = Entity::class("posts");

    bouncer.allow("admin").everything().await?;
    bouncer
        .allow("editor")
        .to_on(["view", "edit", "publish"], posts.clone())
        .await?;
    bouncer.allow(cem).to_on("view", posts.clone()).await?;
    bouncer.allow(cem).to_own(posts.clone()).to("edit").await?;
    bouncer.forbid(cem).to_on("delete", posts).await?;

    bouncer.assign("admin").to(ada).await?;
    bouncer.assign("editor").to(baris).await?;

    Ok(())
}

/// laravel-laratrust with teams: global roles for Ada and Barış, and an editor role that Cem holds only in the
/// `blog` team.
async fn laratrust_rules(ada: &User, baris: &User, cem: &User) -> laravel::Result<()> {
    let laratrust = laravel::resolve::<DbLaratrust>().await?;

    for permission in ["posts.create", "posts.edit", "posts.delete", "users.manage"] {
        laratrust.create_permission(permission).await?;
    }
    for role in ["admin", "editor"] {
        laratrust.create_role(role).await?;
    }
    laratrust.create_team("blog").await?;

    laratrust
        .role("admin")
        .await?
        .give_permissions(["posts.create", "posts.edit", "posts.delete", "users.manage"])
        .await?;
    laratrust
        .role("editor")
        .await?
        .give_permissions(["posts.create", "posts.edit"])
        .await?;

    laratrust.user(ada.subject()).add_role("admin").await?;
    laratrust.user(baris.subject()).add_role("editor").await?;
    laratrust.user(cem.subject()).in_team("blog").add_role("editor").await?;

    Ok(())
}
