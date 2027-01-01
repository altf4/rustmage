//! Layer-four land subtypes, exact attachment links and intrinsic mana.
use crate::support::*;
use rustmage as _;
use rustmage_core::engine::*;

#[test]
fn land_timeline_only_reads_attachments_on_that_incarnation() {
    let p = Player::P0;
    for (sources, count) in [(40, 40), (171, 40), (40, 171), (171, 171)] {
        let mut g = scenario(p);
        let lands: Vec<_> = (0..count)
            .map(|_| put(&mut g, p, "Forest", Zone::Battlefield))
            .collect();
        for _ in 0..sources {
            let aura = put(&mut g, p.other(), "Lithoform Blight", Zone::Battlefield);
            g.state.objects[aura as usize].attached_to = Some(g.object_ref(lands[0]));
        }
        Game::limit_next_legality_check(32 * g.state.objects.len());
        g.check_work(|| {
            ability_evaluation::during_visit(&g, || {
                for &land in &lands {
                    let timeline = subtypes::basic_land_timeline(&g, land);
                    assert_eq!(timeline.lost_original_types, land == lands[0]);
                }
            })
        })
        .expect("land timelines revisited unrelated attachments");
    }
}
