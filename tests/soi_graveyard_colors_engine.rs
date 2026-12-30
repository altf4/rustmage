use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const NONE: Mana = [0; 6];
const WHITE: Mana = [1, 0, 0, 0, 0, 0];
const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const BLACK: Mana = [0, 0, 1, 0, 0, 0];
const RED: Mana = [0, 0, 0, 1, 0, 0];
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];

const GRAVEYARD_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::TAP,
        &[Instruction::AddMana(ManaProduction::GraveyardCardColors)],
    )],
    ..CardRules::EMPTY
};

fn tap(card: CardId, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        payment: NONE,
        counter_payment: Counters::default(),
        production,
    }
}

#[test]
fn sacrificing_a_mana_source_can_add_its_own_color_after_costs() {
    const SACRIFICE: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        activated: &[ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            &[Instruction::AddMana(ManaProduction::GraveyardCardColors)],
        )],
        ..CardRules::EMPTY
    };
    let definition = Card::from_name("Spyglass Siren").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &SACRIFICE)]);
    let actor = Player::P1;
    let mut game = scenario(actor);
    game.state.players[actor.index()].mana = NONE;
    let source = spawn(&mut game, actor, definition, Zone::Battlefield);
    put(&mut game, actor, "Shock", Zone::Graveyard);
    let spell = put(&mut game, actor, "Opt", Zone::Hand);
    let cast = Action::AnnounceCast { card: spell };
    let mut replaced = game.clone();
    put(
        &mut replaced,
        actor.other(),
        "Leyline of the Void",
        Zone::Battlefield,
    );
    reject(&mut replaced, cast.clone());
    let mut backup = replaced.clone();
    put(&mut backup, actor, "Buried Treasure", Zone::Battlefield);
    assert!(
        backup.legal_actions().contains(&cast),
        "the later Treasure can pay blue"
    );
    let mut finality = game.clone();
    finality.add_counter(source, CounterKind::Finality, 1);
    reject(&mut finality, cast.clone());
    let second = spawn(&mut finality, actor, definition, Zone::Battlefield);
    act(&mut finality, cast.clone());
    act(&mut finality, tap(second, NONE));
    act(&mut finality, Action::ChooseMana { production: BLUE });
    pay(&mut finality);
    assert_eq!(finality.object_view(source).zone, Zone::Battlefield);
    assert_eq!(finality.object_view(second).zone, Zone::Graveyard);
    act(&mut replaced, tap(source, RED));
    assert_eq!(replaced.object_view(source).zone, Zone::Exile);
    assert_eq!(replaced.state.players[actor.index()].mana, RED);

    assert!(game.legal_actions().contains(&tap(source, NONE)));
    let mut standalone = game.clone();
    act(&mut standalone, tap(source, NONE));
    assert_eq!(standalone.observe(actor).mana_choices, [BLUE, RED]);
    use rustmage_core::engine::funding::{FundingGoal, FundingState};
    let goal = FundingGoal {
        actor,
        required: BLUE,
        generic: 0,
        reserve: None,
        source: None,
    };
    let world = FundingState::from_game(&game, &goal);
    let step = world
        .moves(&goal)
        .into_iter()
        .find(|step| world.action(step) == tap(source, NONE))
        .expect("a deferred output must be available to the planner");
    let mut outputs = Vec::new();
    world.visit_applied(&step, &mut |next| {
        outputs.push(next.mana);
        false
    });
    assert_eq!(outputs, [BLUE.map(u128::from), RED.map(u128::from)]);
    assert!(
        world.reachable(&goal),
        "the planner must accept the new blue route"
    );
    act(&mut game, cast);
    act(&mut game, tap(source, NONE));
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.observe(actor).mana_choices, [BLUE]);
    assert!(game.observe(actor.other()).mana_choices.is_empty());
    reject(&mut game, Action::ChooseMana { production: RED });
    let choose = Action::ChooseMana { production: BLUE };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &choose)
        .unwrap();
    let mut indexed = scenario(actor.other());
    indexed.restore(&game.snapshot()).unwrap();
    indexed
        .apply_index(actor, indexed.revision(), index)
        .unwrap();
    act(&mut game, choose);
    assert_eq!(game.snapshot(), indexed.snapshot());
    pay(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Stack);
}

#[test]
fn graveyard_color_visits_are_shared_by_mana_sources_in_each_world() {
    use rustmage_core::engine::funding::{FundingGoal, FundingState};

    let definition = Card::from_name("Manalith").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &GRAVEYARD_MANA)]);
    let actor = Player::P1;
    let goal = FundingGoal {
        actor,
        source: None,
        reserve: None,
        required: BLUE,
        generic: 0,
    };
    for (sources, graveyard) in [(1, 1), (32, 1), (1, 128), (32, 128)] {
        let mut game = scenario(actor);
        game.state.players[actor.index()].mana = NONE;
        for _ in 1..sources {
            spawn(&mut game, actor, definition, Zone::Battlefield);
        }
        let last = spawn(&mut game, actor, definition, Zone::Battlefield);
        for _ in 0..graveyard {
            spawn(&mut game, actor, Card::Forest, Zone::Graveyard);
        }
        spawn(&mut game, actor.other(), Card::Divination, Zone::Graveyard);
        for available in [false, true] {
            if available {
                spawn(&mut game, actor, Card::Divination, Zone::Graveyard);
            }
            let rows = game.state.objects.len();
            Game::take_graveyard_color_rows();
            let menu = game.legal_actions();
            assert_eq!(
                Game::take_graveyard_color_rows(),
                rows,
                "one public inventory"
            );
            assert_eq!(menu.contains(&tap(last, BLUE)), available);
            assert_eq!(menu.contains(&tap(last, NONE)), !available);

            let projection = FundingState::from_game(&game, &goal);
            Game::take_graveyard_color_rows();
            let moves = projection.moves(&goal);
            assert_eq!(
                Game::take_graveyard_color_rows(),
                rows,
                "one payment inventory"
            );
            assert_eq!(
                moves.iter().any(|step| {
                    projection.resources[step.resource].id == last && step.production == BLUE
                }),
                available
            );
        }
    }
}

#[test]
fn graveyard_mana_uses_live_colors_of_the_activators_cards() {
    let card = Card::from_name("Manalith").unwrap();
    let _rules = fixture_rules::activate(&[(card, &GRAVEYARD_MANA)]);

    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, card, Zone::Battlefield);
        put(&mut game, player, "Evolving Wilds", Zone::Graveyard);
        put(&mut game, player.other(), "Grizzly Bears", Zone::Graveyard);
        put(&mut game, player.other(), "Murder", Zone::Graveyard);
        let opt = put(&mut game, player, "Opt", Zone::Hand);
        game.state.players[player.index()].mana = NONE;

        let empty_actions = game.legal_actions();
        assert!(
            empty_actions.contains(&tap(source, NONE)),
            "empty graveyard palette"
        );
        for output in [WHITE, BLUE, BLACK, RED, GREEN, COLORLESS] {
            reject(&mut game, tap(source, output));
        }
        let mut empty = game.clone();
        act(&mut empty, tap(source, NONE));
        assert!(empty.object_view(source).tapped);
        assert_eq!(empty.state.players[player.index()].mana, NONE);
        let cast = Action::AnnounceCast { card: opt };
        reject(&mut game, cast.clone());

        let color_source = put(&mut game, player, "Think Twice", Zone::Graveyard);
        put(&mut game, player, "Lightning Helix", Zone::Graveyard);
        let mut no_blue = game.clone();
        no_blue.move_object(color_source, Zone::Exile);
        reject(&mut no_blue, tap(source, BLUE));
        reject(&mut no_blue, cast.clone());
        for output in [NONE, BLACK, GREEN, COLORLESS] {
            reject(&mut game, tap(source, output));
        }
        for output in [WHITE, RED] {
            let mut direct = game.clone();
            act(&mut direct, tap(source, output));
            assert_eq!(direct.state.players[player.index()].mana, output);
        }

        act(&mut game, cast);
        let actions = game.legal_actions();
        let index = actions
            .iter()
            .position(|a| *a == tap(source, BLUE))
            .unwrap();
        let before = game.snapshot();
        let mut indexed = scenario(player.other());
        indexed.restore(&before).unwrap();
        assert_eq!(indexed.legal_actions(), actions);
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, tap(source, BLUE));
        assert_eq!(game.snapshot(), indexed.snapshot());
        pay(&mut game);
        let top = game.top_library_card(player).unwrap();
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: top,
                destination: LibraryDestination::Top,
            },
        );
        settle(&mut game);
        assert_eq!(game.object_view(top).zone, Zone::Hand);
        assert_eq!(game.object_view(opt).zone, Zone::Graveyard);
    }
}
