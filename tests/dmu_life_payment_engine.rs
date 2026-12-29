//! Spell and activation life payments use the live restriction at each cost.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PROHIBITION: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantPayLifeForSpellsOrNonmanaAbilities],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 1, 0, 0, 0,
        ]))],
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn activate_mana(card: CardId, ability: u16) -> Action {
    Action::ActivateMana {
        card,
        ability,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: [0, 0, 1, 0, 0, 0],
    }
}

fn choose_clause(game: &mut Game, clause: CastCostClause) {
    let costs = game.observe(game.actor().unwrap()).cast_costs.unwrap();
    let index = costs
        .clauses
        .iter()
        .position(|row| row.clause == clause && !row.paid)
        .unwrap();
    act(
        game,
        Action::ChooseCastCost {
            clause: index as u16,
        },
    );
}

fn finish_costs(game: &mut Game) {
    for _ in 0..16 {
        if game.state.pending == Pending::Priority {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::BeginOrderedCosts
                    | Action::ChooseCastCost { .. }
                    | Action::FinishTargets
                    | Action::PayCosts { .. }
            )
        });
    }
    panic!("payment did not finish");
}

#[test]
fn printed_and_phyrexian_activation_payments_follow_the_live_ability() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROHIBITION)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let staff = put(&mut game, player, "Staff of Compleation", Zone::Battlefield);
        let skrelv = put(
            &mut game,
            player,
            "Skrelv, Defector Mite",
            Zone::Battlefield,
        );
        let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        reject(&mut game, activate(staff, 3));
        reject(
            &mut game,
            Action::BeginActivate {
                card: staff,
                ability: 3,
                payment: [0; 6],
                counter_payment: Counters::default(),
            },
        );
        let mut mana = game.clone();
        act(&mut mana, activate_mana(staff, 1));
        assert_eq!(mana.state.players[player.index()].life, 18);

        let mut phyrexian = game.clone();
        act(&mut phyrexian, activate(skrelv, 0));
        if matches!(phyrexian.state.pending, Pending::Targets { .. }) {
            act(
                &mut phyrexian,
                Action::ChooseTarget {
                    target: Target::Card(ally),
                },
            );
        }
        let choices = phyrexian.observe(player).cost_choices;
        assert!(!choices.is_empty());
        assert!(
            choices
                .iter()
                .all(|choice| choice.activation_route != Some(ActivationCostRoute::PhyrexianLife))
        );

        let mut phased = game.clone();
        phased.phase_out_batch(&[source]);
        act(&mut phased, activate(staff, 3));
        finish_costs(&mut phased);
        assert_eq!(phased.state.players[player.index()].life, 16);

        let reference = game.object_ref(source);
        game.remove_abilities_exact(
            &[reference],
            reference,
            player,
            AnimationDuration::Permanent,
        );
        act(&mut game, activate(staff, 3));
        finish_costs(&mut game);
        assert_eq!(game.state.players[player.index()].life, 16);
    }
}

#[test]
fn discard_alternative_stays_available_and_mana_can_remove_the_prohibition() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROHIBITION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, player, "Bitter Triumph", Zone::Hand);
    let source = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let announce = Action::AnnounceCast { card: spell };
    let target = Action::ChooseTarget {
        target: Target::Card(victim),
    };
    reject(&mut game, announce.clone());
    let mut paid_with_life = game.clone();
    paid_with_life.record_control(paid_with_life.object_ref(source), player, None);
    reject(&mut paid_with_life, announce.clone());
    act(&mut paid_with_life, activate_mana(source, 0));
    act(&mut paid_with_life, announce.clone());
    act(&mut paid_with_life, target.clone());
    assert_eq!(paid_with_life.object_view(source).zone, Zone::Graveyard);
    act(&mut paid_with_life, Action::BeginOrderedCosts);
    choose_clause(&mut paid_with_life, CastCostClause::Additional);
    act(&mut paid_with_life, Action::ChooseAdditionalLife);
    finish_costs(&mut paid_with_life);
    settle(&mut paid_with_life);
    assert_eq!(paid_with_life.state.players[player.index()].life, 17);
    assert_eq!(paid_with_life.object_view(victim).zone, Zone::Graveyard);

    let discard = put(&mut game, player, "Forest", Zone::Hand);
    act(&mut game, announce);
    act(&mut game, target);
    act(&mut game, Action::BeginOrderedCosts);
    choose_clause(&mut game, CastCostClause::Additional);
    reject(&mut game, Action::ChooseAdditionalLife);
    let object = game.object_ref(discard);
    act(&mut game, Action::ChooseAdditionalCost { object });
    finish_costs(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
}

#[test]
fn x_life_and_mana_value_alternatives_allow_only_zero_while_restricted() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROHIBITION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let vraska = put(&mut game, player, "Vraska, Betrayal's Sting", Zone::Hand);
    let mut phyrexian = game.clone();
    act(&mut phyrexian, Action::AnnounceCast { card: vraska });
    let options = phyrexian.observe(player).cost_choices;
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].phyrexian_life.unwrap_or(0), 0);
    act(
        &mut phyrexian,
        Action::ChooseSpellCost {
            cost: options[0].index,
        },
    );
    finish_costs(&mut phyrexian);
    settle(&mut phyrexian);
    assert_eq!(phyrexian.counter_count(vraska, CounterKind::Loyalty), 6);
    assert_eq!(phyrexian.state.players[player.index()].life, 20);

    let initiate = put(&mut game, player, "Krumar Initiate", Zone::Battlefield);
    let rivalry = put(&mut game, player, "Vicious Rivalry", Zone::Hand);
    for action in [
        activate(initiate, 0),
        Action::AnnounceCast { card: rivalry },
    ] {
        let mut branch = game.clone();
        act(&mut branch, action);
        assert_eq!(
            branch.x_choice().unwrap().intervals,
            vec![XInterval {
                minimum: 0,
                maximum: 0
            }]
        );
        reject(&mut branch, Action::ChooseX { value: 1 });
        act(&mut branch, Action::ChooseX { value: 0 });
        finish_costs(&mut branch);
        assert_eq!(branch.state.players[player.index()].life, 20);
    }

    let owner = player.other();
    let instant = put(&mut game, owner, "Opt", Zone::Library);
    let zero = put(&mut game, owner, "Mox Jasper", Zone::Library);
    let steal = put(&mut game, player, "Inside Information", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: steal });
    act(&mut game, Action::ChooseX { value: 2 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(owner),
        },
    );
    finish_costs(&mut game);
    settle(&mut game);
    for card in [instant, zero] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
        assert!(game.has_exile_life_permission(player, card));
    }
    let exile_cast = |card| Action::AnnounceExileLife {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    reject(&mut game, exile_cast(instant));
    act(&mut game, exile_cast(zero));
    finish_costs(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(zero).zone, Zone::Battlefield);
    assert_eq!(game.state.players[player.index()].life, 20);
}

#[test]
fn life_payments_on_entry_and_during_resolution_still_work() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROHIBITION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let land = put(&mut game, player, "Watery Grave", Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    let action = Action::ChooseEntryLife { pay: true };
    let saved = game.snapshot();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    let mut indexed = game.clone();
    act(&mut game, action.clone());
    indexed.apply_index(player, revision, index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert!(!game.object_view(land).tapped);
    assert_eq!(game.state.players[player.index()].life, 18);

    put(
        &mut game,
        player,
        "Kinzu of the Bleak Coven",
        Zone::Battlefield,
    );
    let victim = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.move_object(victim, Zone::Graveyard);
    game.prepare_triggers();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::PayResolutionLife);
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Exile);
    assert_eq!(game.state.players[player.index()].life, 16);
}
