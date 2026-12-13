use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn token_creatures_keep_their_color_types_size_and_abilities_in_either_players_game() {
    type TokenCase<'a> = (u16, u8, i128, i128, &'a [&'a str], Keywords, bool);
    let specs: &[TokenCase<'_>] = &[
        (5313, 1, 3, 3, &["Angel"], Keywords::FLYING, false),
        (8681, 2, 4, 4, &["Dog", "Illusion"], Keywords::NONE, false),
        (
            8682,
            2,
            1,
            1,
            &["Faerie", "Dragon"],
            Keywords::FLYING,
            false,
        ),
        (
            8683,
            4,
            4,
            4,
            &["God", "Horror"],
            Keywords::DEATHTOUCH,
            true,
        ),
        (8684, 4, 1, 1, &["Skeleton"], Keywords::NONE, false),
        (
            8685,
            4,
            2,
            1,
            &["Spider"],
            Keywords::MENACE.union(Keywords::REACH),
            false,
        ),
        (
            8686,
            4,
            8,
            8,
            &["Zombie", "God"],
            Keywords::INDESTRUCTIBLE,
            true,
        ),
        (5258, 4, 2, 2, &["Zombie"], Keywords::NONE, false),
        (
            8687,
            8,
            1,
            1,
            &["Hamster"],
            Keywords::HASTE.union(Keywords::TRAMPLE),
            true,
        ),
        (7236, 8, 1, 1, &["Devil"], Keywords::NONE, false),
        (5324, 8, 1, 1, &["Goblin"], Keywords::NONE, false),
        (8688, 16, 4, 1, &["Cat"], Keywords::TRAMPLE, true),
        (5412, 16, 2, 2, &["Wolf"], Keywords::NONE, false),
    ];
    for player in [Player::P0, Player::P1] {
        for &(factory, color, power, toughness, types, keywords, legendary) in specs {
            let mut game = scenario(player);
            let first = put(&mut game, player, "Island", Zone::Hand);
            put(&mut game, player, "Forest", Zone::Hand);
            let card = Card::from_catalogue_id(factory);
            game.create_tokens(player, card, 1, false);
            let id = game.controlled_token_ids(player).next().unwrap();
            let view = game.object_view(id);
            assert!(view.is_token() && view.is_creature());
            assert_eq!(view.colors, color, "{factory}");
            assert_eq!(view.is_legendary(), legendary, "{factory}");
            for kind in types {
                assert!(view.has_subtype(kind), "{factory} {kind}");
            }
            assert_eq!(stats(&game, id), (power, toughness), "{factory}");
            assert_eq!(view.keywords, keywords, "{factory}");
            if factory == 8681 {
                game.move_object(first, Zone::Graveyard);
                assert_eq!(stats(&game, id), (2, 2));
                put(&mut game, player.other(), "Mountain", Zone::Hand);
                put(&mut game, player.other(), "Swamp", Zone::Hand);
                put(&mut game, player.other(), "Island", Zone::Hand);
                game.change_controller(game.object_ref(id), player.other());
                assert_eq!(stats(&game, id), (6, 6));
            }
        }
    }
}

#[test]
fn frost_tongue_equips_for_two_and_taps_only_the_attacked_players_creature() {
    let p = Player::P1;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.create_tokens(p, Card::from_catalogue_id(8680), 1, false);
    let gear = g.controlled_token_ids(p).next().unwrap();
    assert!(g.object_view(gear).is_legendary() && g.has_subtype(gear, "Equipment"));
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    act(
        &mut g,
        Action::AnnounceActivate {
            card: gear,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(stats(&g, own), (4, 2));
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: own });
    act(&mut g, Action::FinishAttackers);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    settle(&mut g);
    assert!(g.object_view(foe).tapped);
}
