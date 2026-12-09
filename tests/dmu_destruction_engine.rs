use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

mod support;
use support::*;

const TOKEN: Card = Card::from_catalogue_id(5414);
const TOKEN_SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DestroyCreaturesRememberControllers,
            Instruction::CreateTokensForDestroyedCreatures(TOKEN),
        ],
    ),
    ..CardRules::EMPTY
};
const SMALL_NONLAND_SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DestroyNonlandsAtMostManaValue(
            AmountValue::Fixed(2),
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn redirected_destruction_makes_tokens_for_each_last_controller() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &TOKEN_SWEEP)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let ours = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let stolen = spawn(
        &mut game,
        player.other(),
        Card::GrizzlyBears,
        Zone::Battlefield,
    );
    game.change_controller(game.object_ref(stolen), player);
    let theirs = spawn(
        &mut game,
        player.other(),
        Card::HillGiant,
        Zone::Battlefield,
    );
    let protected = spawn(
        &mut game,
        player.other(),
        Card::GrizzlyBears,
        Zone::Battlefield,
    );
    game.state.objects[protected as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    put(&mut game, player, "Rest in Peace", Zone::Battlefield);
    let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);

    for id in [ours, stolen, theirs] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(game.object_view(protected).zone, Zone::Battlefield);
    for (controller, expected) in [(player, 2), (player.other(), 1)] {
        let tokens: Vec<_> = game.controlled_token_ids(controller).collect();
        assert_eq!(tokens.len(), expected);
        assert!(tokens.iter().all(|&id| game.object_view(id).card == TOKEN));
    }
}

#[test]
fn an_animated_land_is_excluded_even_when_its_mana_value_qualifies() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &SMALL_NONLAND_SWEEP)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Restless Cottage", Zone::Battlefield);
    let small = spawn(
        &mut game,
        player.other(),
        Card::GrizzlyBears,
        Zone::Battlefield,
    );
    let large = spawn(
        &mut game,
        player.other(),
        Card::HillGiant,
        Zone::Battlefield,
    );
    let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: land,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.current_kinds(land) & 3, 3);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert_eq!(game.object_view(small).zone, Zone::Graveyard);
    assert_eq!(game.object_view(large).zone, Zone::Battlefield);
}

const BLINK_ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        generic: 1,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::BlinkSourceUntilEndStep],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};
const SELF_BLINK: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[BLINK_ABILITY],
    ..CardRules::EMPTY
};
const CREW_BLINK: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::BlinkCrewContributorsUntilEndStep],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost::ZERO,
        program: &[Instruction::Crew { minimum: 1 }],
        ..BLINK_ABILITY
    }],
    extras: &rustmage_core::cards::authored::CardExtras {
        vehicle_stats: Some(Stats {
            power: 3,
            toughness: 6,
        }),
        ..rustmage_core::cards::authored::CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn end_step(game: &mut Game) {
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    settle(game);
}

#[test]
fn exact_source_blink_returns_to_its_owner_in_the_next_end_step() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SELF_BLINK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(
        &mut game,
        player.other(),
        Card::GrizzlyBears,
        Zone::Battlefield,
    );
    game.change_controller(game.object_ref(source), player);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    let mut stale = game.clone();
    stale.move_object(source, Zone::Hand);
    stale.move_object(source, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(source).zone, Zone::Battlefield);

    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    end_step(&mut game);
    let returned = game.object_view(source);
    assert_eq!(returned.zone, Zone::Battlefield);
    assert_eq!(returned.controller, player.other());
    assert!(!returned.tapped);
}

#[test]
fn crew_blink_uses_the_paid_incarnations_even_after_the_vehicle_leaves() {
    let vehicle = Card::from_name("Unidentified Hovership").unwrap();
    let _rules = fixture_rules::activate(&[(vehicle, &CREW_BLINK)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, vehicle, Zone::Battlefield);
    let contributor = spawn(
        &mut game,
        player.other(),
        Card::GrizzlyBears,
        Zone::Battlefield,
    );
    game.change_controller(game.object_ref(contributor), player);
    let replaced = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    for id in [contributor, replaced] {
        let object = game.object_ref(id);
        act(&mut game, Action::ChooseCrewer { object });
    }
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    game.move_object(source, Zone::Hand);
    game.move_object(replaced, Zone::Hand);
    game.move_object(replaced, Zone::Battlefield);
    settle(&mut game);

    assert_eq!(game.object_view(contributor).zone, Zone::Exile);
    assert_eq!(game.object_view(replaced).zone, Zone::Battlefield);
    end_step(&mut game);
    let returned = game.object_view(contributor);
    assert_eq!(returned.zone, Zone::Battlefield);
    assert_eq!(returned.controller, player.other());
    assert!(returned.tapped);
}

#[test]
fn crew_blink_with_only_tokens_still_creates_the_delayed_trigger() {
    let vehicle = Card::from_name("Unidentified Hovership").unwrap();
    let _rules = fixture_rules::activate(&[(vehicle, &CREW_BLINK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, vehicle, Zone::Battlefield);
    let token = game.state.objects.len() as CardId;
    game.create_tokens(player, TOKEN, 1, false);
    assert!(game.on_battlefield(token));
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let object = game.object_ref(token);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);
    assert!(!game.on_battlefield(token));

    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    assert_eq!(
        game.state.stack.last().unwrap().kind,
        StackKind::DelayedReturn
    );
    settle(&mut game);
    assert!(!game.on_battlefield(token));
}
