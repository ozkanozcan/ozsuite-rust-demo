use laravel::db::seeder;
use laravel::model::create;
use laravel_404to301::Redirect;
use laravel_sqids::EncodedModel;

use crate::models::Post;

/// Demo posts with Turkish titles and the redirect rule that points an old URL at the first one.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let first = create!(Post {
        title: "Çalışma Şekli",
        body: "<p>Bu yazı <strong>laravel-slug</strong> ile Türkçe başlıktan üretilen bir slug taşır.</p>\
               <script>alert('removed by laravel-purifier')</script>",
    })
    .await?;

    create!(Post {
        title: "İstanbul'da Çarşı, Şeker ve Öğüt",
        body: "<p>Adresteki kimlik <em>laravel-sqids</em> ile kodlanır.</p>",
    })
    .await?;

    create!(Post {
        title: "Ğüzel Günler, Işıklı Yollar",
        body: "<p>Breadcrumbs and JSON-LD come from <code>laravel-breadcrumbs</code>.</p>",
    })
    .await?;

    create!(Redirect {
        from_url: "/old-post",
        to_url: format!("/posts/{}", first.encoded_id().await?),
        redirect_code: 301_u16,
        note: "Seeded by the demo: the old URL of the first post",
    })
    .await?;

    Ok(())
}
