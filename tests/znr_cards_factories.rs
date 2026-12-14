use rustmage as _;
use rustmage_core::{cards::*, engine::*};

mod support;
use support::*;

const ANGEL_WARRIOR: Card = Card::from_catalogue_id(9595);
const CAT: Card = Card::from_catalogue_id(9596);
const KOR_WARRIOR: Card = Card::from_catalogue_id(9597);
const ILLUSION: Card = Card::from_catalogue_id(9598);
const HYDRA: Card = Card::from_catalogue_id(9599);
const GOBLIN_CONSTRUCT: Card = Card::from_catalogue_id(9600);

fn token(game: &mut Game, player: Player, recipe: Card) -> CardId {
    game.create_tokens(player, recipe, 1, false);
    game.controlled_token_ids(player)
        .find(|&id| game.object_view(id).card == recipe)
        .unwrap()
}

#[test]
fn fixed_factories_create_their_own_public_characteristics() {
    let recipes = [
        (
            ANGEL_WARRIOR,
            1,
            1,
            (4, 4),
            &["Angel", "Warrior"][..],
            Keywords::FLYING,
        ),
        (CAT, 1, 1, (1, 1), &["Cat"][..], Keywords::NONE),
        (
            KOR_WARRIOR,
            1,
            1,
            (1, 1),
            &["Kor", "Warrior"][..],
            Keywords::NONE,
        ),
        (
            GOBLIN_CONSTRUCT,
            17,
            0,
            (0, 1),
            &["Goblin", "Construct"][..],
            Keywords::CANT_BLOCK,
        ),
    ];
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        for (recipe, kinds, colors, size, subtypes, keywords) in recipes {
            let id = token(&mut game, player, recipe);
            for viewer in [player, player.other()] {
                let view = game.observe(viewer);
                let object = view.objects.iter().find(|object| object.id == id).unwrap();
                assert_eq!((object.card, object.controller), (recipe, player));
                assert!(object.is_token() && object.is_creature() && !object.tapped);
                assert_eq!(
                    (object.kinds, object.colors, object.keywords),
                    (kinds, colors, keywords)
                );
                assert_eq!((object.power, object.toughness), size);
                assert!(subtypes.iter().all(|subtype| object.has_subtype(subtype)));
            }
        }
    }
}

#[test]
fn each_sized_factory_keeps_its_own_sampled_base_and_printed_colors() {
    let player = Player::P1;
    let mut game = scenario(player);
    for (recipe, size, color_mask, subtype) in
        [(ILLUSION, 3, 2, "Illusion"), (HYDRA, 5, 20, "Hydra")]
    {
        game.create_sized_token(player, recipe, size);
        let id = game
            .controlled_token_ids(player)
            .find(|&id| game.object_view(id).card == recipe)
            .unwrap();
        let object = game.object_view(id);
        assert!(object.is_token() && object.has_subtype(subtype));
        assert_eq!(object.colors, color_mask);
        assert_eq!(stats(&game, id), (size as i128, size as i128));
        game.create_sized_token(player, recipe, size + 1);
        assert_eq!(stats(&game, id), (size as i128, size as i128));
        let expected = (size as i128 + 1, size as i128 + 1);
        assert!(game.controlled_token_ids(player).any(|other| {
            other != id && game.object_view(other).card == recipe && stats(&game, other) == expected
        }));
    }
}

#[test]
fn goblin_construct_deals_damage_only_on_its_controllers_upkeep() {
    let player = Player::P0;
    for active in [player, player.other()] {
        let mut game = scenario(active);
        let id = token(&mut game, player, GOBLIN_CONSTRUCT);
        game.begin_step(Step::Upkeep);
        game.prepare_triggers();
        let own_upkeep = active == player;
        assert_eq!(game.state.stack.len(), usize::from(own_upkeep));
        if own_upkeep {
            let trigger = game.state.stack.last().unwrap();
            assert_eq!(trigger.source.unwrap().object, game.object_ref(id));
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].life,
            20 - i128::from(own_upkeep)
        );
        assert_eq!(game.state.players[player.other().index()].life, 20);
        assert_eq!(
            game.state.objects[id as usize].dealt_damage_this_turn,
            own_upkeep
        );
    }
}

#[test]
fn goblin_construct_cannot_block_when_an_ordinary_creature_can() {
    let attacker_controller = Player::P0;
    let defender = attacker_controller.other();
    let mut game = scenario(attacker_controller);
    let attacker = put(
        &mut game,
        attacker_controller,
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let ordinary = put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
    let construct = token(&mut game, defender, GOBLIN_CONSTRUCT);

    for _ in 0..16 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(&mut game, Action::Pass);
    }
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    for _ in 0..16 {
        if game.state.pending == Pending::Blockers {
            break;
        }
        act(&mut game, Action::Pass);
    }
    reject(
        &mut game,
        Action::Block {
            blocker: construct,
            attacker,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: ordinary,
            attacker,
        },
    );
    act(&mut game, Action::FinishBlockers);
    assert!(game.permanent_blocked_this_turn(game.object_ref(ordinary)));
}
