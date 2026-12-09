use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn both_printed_profiles_keep_their_keywords_abilities_and_physical_identity() {
    use Keywords as K;
    let p = Player::P0;
    for (name, full, small, keywords, color) in [
        ("Blitz Automaton", (6, 4), (3, 2), K::HASTE, 8),
        ("Goring Warplow", (5, 4), (1, 1), K::DEATHTOUCH, 4),
        (
            "Phyrexian Fleshgorger",
            (7, 5),
            (3, 3),
            K::LIFELINK.union(K::MENACE),
            4,
        ),
        ("Fallaji Dragon Engine", (5, 5), (1, 3), K::FLYING, 8),
        (
            "Skitterbeam Battalion",
            (4, 4),
            (2, 2),
            K::HASTE.union(K::TRAMPLE),
            8,
        ),
    ] {
        for prototype in [false, true] {
            let mut g = scenario(p);
            let id = put(&mut g, p, name, Zone::Hand);
            let physical = g.object_view(id).card;
            if prototype {
                act(
                    &mut g,
                    Action::AnnouncePrototype {
                        card: id,
                        flash_surcharge: false,
                    },
                );
                pay(&mut g);
            } else {
                cast(&mut g, id, None);
            }
            settle(&mut g);
            let expected = if prototype { small } else { full };
            assert_eq!(stats(&g, id), expected, "{name}");
            assert_eq!(g.object_view(id).colors, if prototype { color } else { 0 });
            assert!(g.keywords(id).contains(keywords));
            if name == "Skitterbeam Battalion" {
                let copies: Vec<_> = g.controlled_token_ids(p).collect();
                assert_eq!(copies.len(), 2);
                for copy in copies {
                    assert_eq!(stats(&g, copy), expected);
                    assert_eq!(g.object_view(copy).colors, g.object_view(id).colors);
                }
            }
            if name == "Fallaji Dragon Engine" {
                act(
                    &mut g,
                    Action::AnnounceActivate {
                        card: id,
                        ability: 0,
                        counter_payment: Counters::default(),
                    },
                );
                pay(&mut g);
                settle(&mut g);
                assert_eq!(stats(&g, id), (expected.0 + 1, expected.1));
            }
            if name == "Phyrexian Fleshgorger" {
                act(&mut g, Action::Pass);
                let spell = put(&mut g, p.other(), "Shock", Zone::Hand);
                cast(&mut g, spell, Some(Target::Card(id)));
                act(&mut g, Action::Pass);
                act(&mut g, Action::Pass);
                assert_eq!(
                    g.observe(p.other()).resolution_payment.unwrap().life,
                    Some(expected.0)
                );
                act(&mut g, Action::DeclineResolutionLife);
                settle(&mut g);
                assert_eq!(g.object_view(id).damage, 0);
            }
            g.move_object(id, Zone::Hand);
            assert_eq!(g.object_view(id).card, physical);
        }
    }
}
