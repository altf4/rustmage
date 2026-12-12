use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn new_capenna_factories_create_the_exact_creatures() {
    let player = Player::P0;
    for (identity, subtypes, colors, expected, keyword) in [
        ("fish", &["Fish"][..], 2, (1, 1), Keywords::CANT_BE_BLOCKED),
        ("wizard", &["Wizard"][..], 2, (1, 1), Keywords::NONE),
        (
            "ogre-warrior",
            &["Ogre", "Warrior"][..],
            4,
            (4, 3),
            Keywords::NONE,
        ),
        ("rogue", &["Rogue"][..], 4, (2, 2), Keywords::NONE),
        ("devil", &["Devil"][..], 8, (1, 1), Keywords::NONE),
        ("cat", &["Cat"][..], 16, (2, 2), Keywords::HASTE),
        ("dog", &["Dog"][..], 16, (3, 1), Keywords::VIGILANCE),
        (
            "rhino-warrior",
            &["Rhino", "Warrior"][..],
            16,
            (4, 4),
            Keywords::NONE,
        ),
        ("citizen", &["Citizen"][..], 17, (1, 1), Keywords::NONE),
    ] {
        let identity = format!("@token/snc-{identity}");
        let token = Card::from_name(&identity).unwrap();
        assert!(token.is_supported(), "{identity}");
        assert_eq!(token.token_info().unwrap().factory_identity, identity);
        assert_eq!(token.colors(), colors, "{identity}");
        assert!(subtypes.iter().all(|subtype| token.has_subtype(subtype)));
        let mut game = scenario(player);
        let [created] = game.create_token_batch_capture(player, token, 1, false, None, true)[..]
        else {
            panic!("expected one {identity}")
        };
        assert_eq!(stats(&game, created.card), expected);
        assert_eq!(game.keywords(created.card), keyword);
        assert_eq!(game.object_view(created.card).controller, player);
    }
}

#[test]
fn wizard_sacrifice_counters_only_a_noncreature_spell_and_can_be_paid_for() {
    let owner = Player::P0;
    let opponent = owner.other();
    let mut game = scenario(opponent);
    let definition = Card::from_name("@token/snc-wizard").unwrap();
    let wizard = game.create_token_batch_capture(owner, definition, 1, false, None, true)[0];
    let creature = put(&mut game, opponent, "Grizzly Bears", Zone::Hand);
    cast(&mut game, creature, None);
    act(&mut game, Action::Pass);
    let activate = Action::AnnounceActivate {
        card: wizard.card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, activate.clone());
    settle(&mut game);

    let spell = put(&mut game, opponent, "Shock", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(owner)));
    act(&mut game, Action::Pass);
    act(&mut game, activate);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(spell),
        },
    );
    pay(&mut game);
    assert_ne!(game.object_view(wizard.card).zone, Zone::Battlefield);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(opponent));
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    settle(&mut declined);
    assert_eq!(declined.state.players[owner.index()].life, 20);
    choose(&mut game, |a| matches!(a, Action::PayResolutionMana { .. }));
    settle(&mut game);
    assert_eq!(game.state.players[owner.index()].life, 18);
}

#[test]
fn devil_death_trigger_can_target_a_player_and_deals_one() {
    let player = Player::P0;
    let mut game = scenario(player);
    let definition = Card::from_name("@token/snc-devil").unwrap();
    let devil = game.create_token_batch_capture(player, definition, 1, false, None, true)[0];
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(devil.card)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    if let Some(action) = game
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::PutTrigger { .. }))
    {
        act(&mut game, action);
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 19);
}
