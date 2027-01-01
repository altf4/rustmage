use crate::support::*;
use rustmage_core::engine::*;

#[test]
fn other_colored_bonuses_share_provider_work_and_exclude_each_source_once() {
    let p = Player::P0;
    for n in [40, 171] {
        let mut game = scenario(p);
        let ids: Vec<_> = (0..n)
            .map(|_| put(&mut game, p, "Wilt-Leaf Liege", Zone::Battlefield))
            .collect();
        let opponent = put(&mut game, p.other(), "Wilt-Leaf Liege", Zone::Battlefield);
        let green = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let blue = put(&mut game, p, "Air Elemental", Zone::Battlefield);
        for attacking in [false, true] {
            if attacking {
                for &card in &ids {
                    game.state.attackers.push(Attacker {
                        card,
                        defender: Some(CombatDefender::Player(p.other())),
                        blocked: false,
                    });
                }
            }
            Game::limit_next_legality_check(200 * game.state.objects.len());
            game.check_work(|| {
                let query = game.characteristic_query();
                for &id in &ids {
                    let stats = query.stats(id);
                    let expected = 4 + 2 * (n - 1);
                    assert_eq!((stats.power, stats.toughness), (expected, expected));
                }
                assert_eq!(query.stats(green).power, 2 + n);
                assert_eq!(query.stats(blue).power, 4);
                assert_eq!(query.stats(opponent).power, 4);
            })
            .expect("colored bonuses must not rescan all providers per recipient");
        }
        game.change_controller(game.object_ref(ids[0]), p.other());
        assert_eq!(stats(&game, green), (n + 1, n + 1));
        assert_eq!(stats(&game, opponent), (6, 6));
    }
}
