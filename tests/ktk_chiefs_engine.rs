use crate::support::*;
use rustmage_core::{cards::*, engine::*};

// The two Chiefs use the same other-controlled-subtype bonus as Mistbinder.
// A single borrowed query must not visit each provider for each recipient.
#[test]
fn other_creatures_of_a_subtype_share_bonuses_without_counting_the_source() {
    let p = Player::P0;
    let q = p.other();
    for n in [40, 171] {
        let mut g = scenario(p);
        let providers: Vec<_> = (0..n)
            .map(|_| put(&mut g, p, "Merfolk Mistbinder", Zone::Battlefield))
            .collect();
        let ally = put(&mut g, p, "River Sneak", Zone::Battlefield);
        let wrong_type = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut g, q, "River Sneak", Zone::Battlefield);
        for attacking in [false, true] {
            if attacking {
                g.change_controller(g.object_ref(providers[0]), q);
                g.state.step = Step::Blockers;
                for &card in &providers[1..] {
                    g.state.attackers.push(Attacker {
                        card,
                        defender: Some(CombatDefender::Player(q)),
                        blocked: false,
                    });
                }
            }
            let size = 1 + n as i128 - i128::from(attacking);
            Game::take_layered_stat_work();
            Game::limit_next_legality_check(200 * g.state.objects.len());
            g.check_work(|| {
                let query = g.characteristic_query();
                for &id in &providers[usize::from(attacking)..] {
                    assert_eq!(
                        query.stats(id),
                        Stats {
                            power: size,
                            toughness: size
                        }
                    );
                }
                assert_eq!(
                    query.stats(ally),
                    Stats {
                        power: size,
                        toughness: size
                    }
                );
                assert_eq!(
                    query.stats(wrong_type),
                    Stats {
                        power: 2,
                        toughness: 2
                    }
                );
                assert_eq!(query.stats(enemy).power, 1 + i128::from(attacking));
                if attacking {
                    assert_eq!(query.stats(providers[0]).power, 2);
                }
            })
            .expect("one indexed visit must cover the army");
            let (visits, _) = Game::take_layered_stat_work();
            assert!(
                visits <= 3 * n,
                "{visits} provider visits for {n} creatures"
            );
        }
    }
}
