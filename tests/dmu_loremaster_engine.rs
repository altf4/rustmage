//! Source-independent spell increases survive the optional draw's controller.
mod support;

use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};
use support::*;

const EXTRA_DRAW: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Draw,
            relation: CastRelation::Any,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayDrawForPlayer {
                player: PlayerSet::Active,
                skip: 2,
            },
            Instruction::Draw(PlayerSet::Active, 1),
            Instruction::IncreaseSpellGenericCostThisTurn(PlayerSet::Active, 2),
        ],
    }],
    ..CardRules::EMPTY
};

const DRAW_PROHIBITION: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantDrawCards],
    }],
    ..CardRules::EMPTY
};

fn begin_draw_step(game: &mut Game) {
    game.state.step = Step::Upkeep;
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.state.step, Step::Draw);
}

fn offer_draw(game: &mut Game, player: Player) {
    assert_eq!(game.state.pending, Pending::Priority);
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.actor(), Some(player));
    assert!(matches!(game.state.pending, Pending::EffectOptional { .. }));
}

fn increase(game: &Game, player: Player) -> u64 {
    game.observe(player).players[player.index()]
        .turn_cast_grants
        .map_or(0, |grants| grants.generic_cost_increase)
}

fn main_phase(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.state.step, Step::Main1);
}

#[test]
fn draw_step_choices_stack_only_for_the_active_player_and_survive_source_loss() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EXTRA_DRAW)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let first = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let second = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let spell = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        begin_draw_step(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);

        offer_draw(&mut game, player);
        let checkpoint = game.snapshot();
        let accept = Action::ChooseOptional { accept: true };
        assert_eq!(
            game.apply(player.other(), accept.clone()),
            Err(Error::WrongActor)
        );
        assert_eq!(game.snapshot(), checkpoint);
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == accept)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, accept.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(increase(&game, player), 2);

        offer_draw(&mut game, player);
        act(&mut game, accept);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
        assert_eq!(increase(&game, player), 4);
        assert_eq!(increase(&game, player.other()), 0);

        indexed.restore(&checkpoint).unwrap();
        act(&mut indexed, Action::ChooseOptional { accept: false });
        assert_eq!(increase(&indexed, player), 0);
        offer_draw(&mut indexed, player);
        act(&mut indexed, Action::ChooseOptional { accept: false });
        assert_eq!(
            indexed.state.players[player.index()].cards_drawn_this_turn,
            1
        );

        game.move_object(first, Zone::Graveyard);
        game.move_object(second, Zone::Graveyard);
        main_phase(&mut game);
        game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 4];
        let announce = Action::AnnounceCast { card: spell };
        reject(&mut game, announce.clone());
        game.state.players[player.index()].mana[5] = 5;
        act(&mut game, announce);
        assert_eq!(game.mana_payment_domain().unwrap().generic, 5);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(increase(&game, player), 4);
        game.state.step = Step::Cleanup;
        game.finish_cleanup();
        assert_eq!(increase(&game, player), 0);
    }
}

#[test]
fn free_casts_pay_the_increase_and_affinity_applies_afterward() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EXTRA_DRAW)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let voyage = put(&mut game, player, "Voyage Home", Zone::Hand);
    for _ in 0..6 {
        put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    }
    begin_draw_step(&mut game);
    offer_draw(&mut game, player);
    act(&mut game, Action::ChooseOptional { accept: true });
    main_phase(&mut game);

    let mut affinity = game.clone();
    affinity.state.players[player.index()].mana = [1, 1, 0, 0, 0, 0];
    let announce = Action::AnnounceCast { card: voyage };
    reject(&mut affinity, announce.clone());
    affinity.state.players[player.index()].mana[5] = 1;
    act(&mut affinity, announce);
    assert_eq!(affinity.mana_payment_domain().unwrap().generic, 1);
    pay(&mut affinity);
    settle(&mut affinity);

    game.grant_next_creature_free(player);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    let free = Action::AnnounceFree {
        card: creature,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    reject(&mut game, free.clone());
    game.state.players[player.index()].mana[5] = 2;
    act(&mut game, free);
    assert_eq!(game.mana_payment_domain().unwrap().generic, 2);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(increase(&game, player), 2);
}

#[test]
fn a_skipped_draw_pays_the_resolution_cost_and_a_prohibition_forbids_the_choice() {
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &EXTRA_DRAW), (bear, &DRAW_PROHIBITION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let mut prohibited = game.clone();
    put(
        &mut prohibited,
        player.other(),
        "Bear Cub",
        Zone::Battlefield,
    );
    begin_draw_step(&mut prohibited);
    settle(&mut prohibited);
    assert_eq!(
        prohibited.state.players[player.index()].cards_drawn_this_turn,
        0
    );
    assert_eq!(increase(&prohibited, player), 0);

    for object in game.state.players[player.index()].library.clone() {
        game.move_object(object, Zone::Exile);
    }
    put(&mut game, player, "Living Conundrum", Zone::Battlefield);
    begin_draw_step(&mut game);
    offer_draw(&mut game, player);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.outcome().is_none());
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    assert_eq!(increase(&game, player), 2);
}
