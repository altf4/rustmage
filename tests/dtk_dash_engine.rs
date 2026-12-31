//! Dragons of Tarkir Dash and cast-route proofs before the set is linked.
use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const DASH_PRICE: ManaCost = ManaCost::with_symbols(3, &[ChoiceColor::Red]);
const DASH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::HASTE).when(StatValue::SourceDashed),
        )],
    }],
    extras: &CardExtras {
        dash_cost: Some(DASH_PRICE),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const REDUCER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: false,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::Dash(2),
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        })],
    }],
    ..CardRules::EMPTY
};

fn dash(game: &Game, card: CardId, origin: PaidCastOrigin) -> Action {
    Action::AnnounceDash {
        object: game.object_ref(card),
        face: CastFace::Normal,
        origin,
        flash_surcharge: false,
    }
}

fn indexed_branch(game: &mut Game, action: Action) {
    let before = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| candidate == &action)
        .unwrap_or_else(|| panic!("missing {action:?}"));
    let mut reconstructed = scenario(P);
    reconstructed.restore(&before).unwrap();
    reconstructed
        .apply_index(
            reconstructed.actor().unwrap(),
            reconstructed.revision(),
            index,
        )
        .unwrap();
    assert_eq!(game.snapshot(), before);
    act(game, action);
    assert_eq!(reconstructed.snapshot(), game.snapshot());
}

fn advance_to_return(game: &mut Game) {
    for _ in 0..48 {
        if game
            .state
            .stack
            .iter()
            .any(|item| item.kind == StackKind::DelayedReturn)
        {
            assert_eq!(game.state.step, Step::End);
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
            )
        });
    }
    panic!("Dash did not schedule a next-end-step trigger");
}

#[test]
fn dash_is_an_alternative_payment_with_owned_haste_and_a_return_to_the_owners_hand() {
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(bear, &DASH)]);
    let mut game = scenario(P);
    let creature = spawn(&mut game, P, bear, Zone::Hand);
    let counterspell = put(&mut game, Q, "Counterspell", Zone::Hand);
    game.state.players[P.index()].mana = [0, 0, 0, 1, 1, 3];

    let mut ordinary = game.clone();
    cast(&mut ordinary, creature, None);
    settle(&mut ordinary);
    assert!(!ordinary.keywords(creature).contains(Keywords::HASTE));
    assert!(ordinary.observe(P).delayed_returns.is_empty());

    let action = dash(&game, creature, PaidCastOrigin::Ordinary);
    indexed_branch(&mut game, action);
    pay(&mut game);
    let spell = game.state.stack.last().unwrap();
    let receipt = spell.cast.unwrap();
    assert_eq!(receipt.method, CastMethod::Dash);
    assert_eq!(receipt.payment.iter().sum::<u32>(), 4);
    assert_eq!(receipt.payment[ChoiceColor::Red.index()], 1);
    assert_eq!(spell.mana_value(), 2);

    let mut countered = game.clone();
    act(&mut countered, Action::Pass);
    cast(&mut countered, counterspell, Some(Target::Spell(creature)));
    settle(&mut countered);
    assert_eq!(countered.object_view(creature).zone, Zone::Graveyard);
    assert!(countered.observe(P).delayed_returns.is_empty());

    settle(&mut game);
    let entrant = game.object_ref(creature);
    assert!(game.keywords(creature).contains(Keywords::HASTE));
    let view = game.observe(P);
    assert_eq!(view.delayed_returns.len(), 1);
    assert_eq!(view.delayed_returns[0].returning.object, entrant);
    assert!(view.delayed_returns[0].returning.to_owner_hand);
    game.record_control(entrant, Q, None);
    assert!(game.keywords(creature).contains(Keywords::HASTE));
    game.remove_abilities_exact(&[entrant], entrant, Q, AnimationDuration::Permanent);
    assert!(!game.keywords(creature).contains(Keywords::HASTE));

    let mut reentered = game.clone();
    reentered.move_object(creature, Zone::Exile);
    reentered.move_object(creature, Zone::Battlefield);
    let next = reentered.object_ref(creature);
    assert_ne!(next, entrant);
    assert!(!reentered.keywords(creature).contains(Keywords::HASTE));
    advance_to_return(&mut reentered);
    settle(&mut reentered);
    assert_eq!(reentered.object_ref(creature), next);
    assert!(reentered.on_battlefield(creature));

    advance_to_return(&mut game);
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.controller, P);
    assert_eq!(game.object_ref(creature), entrant);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert_eq!(game.object_view(creature).owner, P);
}

#[test]
fn a_dashed_spell_copy_preserves_the_chosen_alternative_and_its_token_returns() {
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(bear, &DASH)]);
    let mut game = scenario(P);
    let creature = spawn(&mut game, P, bear, Zone::Hand);
    let copier = put(&mut game, P, "See Double", Zone::Hand);
    let action = dash(&game, creature, PaidCastOrigin::Ordinary);
    act(&mut game, action);
    pay(&mut game);
    act(&mut game, Action::AnnounceCast { card: copier });
    act(&mut game, Action::ChooseMode { mode: 0 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(creature),
        },
    );
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.cast.unwrap().method, CastMethod::Dash);
    assert_eq!(copy.cast.unwrap().payment, [0; 6]);
    let token = copy.source.unwrap().id;

    settle(&mut game);
    assert!(game.object_view(token).is_token());
    assert!(game.keywords(token).contains(Keywords::HASTE));
    let observed = game.observe(P);
    assert_eq!(observed.delayed_returns.len(), 2);
    assert!(
        observed
            .delayed_returns
            .iter()
            .any(|row| row.returning.object == game.object_ref(token))
    );
    advance_to_return(&mut game);
    if !matches!(game.state.pending, Pending::Priority) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert!(!game.on_battlefield(token));
}

#[test]
fn dash_reduction_counts_live_controlled_providers_only_and_preserves_colored_mana() {
    let bear = Card::from_name("Bear Cub").unwrap();
    let giant = Card::HillGiant;
    let _rules = fixture_rules::activate(&[(bear, &DASH), (giant, &REDUCER)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, bear, Zone::Hand);
    spawn(&mut game, Q, giant, Zone::Battlefield);
    game.state.players[P.index()].mana = [0, 0, 0, 1, 0, 0];
    let action = dash(&game, spell, PaidCastOrigin::Ordinary);
    reject(&mut game, action.clone());

    spawn(&mut game, P, giant, Zone::Battlefield);
    reject(&mut game, action.clone());
    let second = spawn(&mut game, P, giant, Zone::Battlefield);
    let mut wrong_color = game.clone();
    wrong_color.state.players[P.index()].mana = [0, 0, 0, 0, 0, 4];
    reject(&mut wrong_color, action.clone());
    let mut ordinary = game.clone();
    ordinary.state.players[P.index()].mana = [0, 0, 0, 0, 1, 0];
    reject(&mut ordinary, Action::AnnounceCast { card: spell });

    let mut disabled = game.clone();
    let reference = disabled.object_ref(second);
    disabled.remove_abilities_exact(&[reference], reference, P, AnimationDuration::Permanent);
    reject(&mut disabled, action.clone());

    spawn(
        &mut game,
        P,
        Card::from_name("Geist-Fueled Scarecrow").unwrap(),
        Zone::Battlefield,
    );
    indexed_branch(&mut game, action);
    pay(&mut game);
    let receipt = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(receipt.method, CastMethod::Dash);
    assert_eq!(receipt.payment, [0, 0, 0, 1, 0, 0]);
}

#[test]
fn dash_needs_an_independent_graveyard_permission_and_rejects_stale_objects() {
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(bear, &DASH)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, bear, Zone::Graveyard);
    let original = game.object_ref(spell);
    let action = dash(&game, spell, PaidCastOrigin::Ordinary);
    reject(&mut game, action.clone());
    game.grant_graveyard_permission(P, original, GraveyardCastKind::Flashback);
    reject(&mut game, action.clone());
    game.grant_graveyard_permission(P, original, GraveyardCastKind::Cast);
    let mut wrong_object = game.clone();
    wrong_object.move_object(spell, Zone::Exile);
    wrong_object.move_object(spell, Zone::Graveyard);
    reject(&mut wrong_object, action.clone());

    indexed_branch(&mut game, action);
    pay(&mut game);
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (cast.origin, cast.method),
        (Zone::Graveyard, CastMethod::Dash)
    );
    settle(&mut game);
    assert!(game.keywords(spell).contains(Keywords::HASTE));
}

#[test]
fn dash_keeps_the_exact_library_permission_and_its_counter_cost() {
    const TOP: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::LookAtLibraryTop,
                StaticAbilityFragment::CastFromLibraryTopByRemovingCreatureCounter,
            ],
        }],
        ..CardRules::EMPTY
    };
    let bear = Card::from_name("Bear Cub").unwrap();
    let bow = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(bear, &DASH), (bow, &TOP)]);
    let mut game = scenario(P);
    let provider = spawn(&mut game, P, bow, Zone::Battlefield);
    let donor = spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
    let spell = spawn(&mut game, P, bear, Zone::Library);
    let origin = PaidCastOrigin::LibraryTop {
        permission: LibraryTopCastPermission {
            source: game.object_ref(provider),
            definition: bow,
            ability: 0,
            copy_origin: None,
        },
    };
    let action = dash(&game, spell, origin);
    reject(&mut game, action.clone());
    game.add_counter(donor, CounterKind::Shield, 1);
    let ordinary = dash(&game, spell, PaidCastOrigin::Ordinary);
    reject(&mut game, ordinary);
    assert!(game.observe(Q).known_library_top[P.index()].is_none());

    indexed_branch(&mut game, action);
    act(&mut game, Action::BeginOrderedCosts);
    let costs = game
        .state
        .announcing
        .as_ref()
        .unwrap()
        .cast_costs
        .as_ref()
        .unwrap();
    let counter = costs
        .clauses
        .iter()
        .position(|row| row.clause == CastCostClause::OriginCounters(1))
        .unwrap() as u16;
    act(&mut game, Action::ChooseCastCost { clause: counter });
    let object = game.object_ref(donor);
    indexed_branch(
        &mut game,
        Action::ChooseCreatureCounterCost {
            object,
            counter: CounterKind::Shield,
        },
    );
    let costs = game
        .state
        .announcing
        .as_ref()
        .unwrap()
        .cast_costs
        .as_ref()
        .unwrap();
    let mana = costs
        .clauses
        .iter()
        .position(|row| row.clause == CastCostClause::Mana)
        .unwrap() as u16;
    act(&mut game, Action::ChooseCastCost { clause: mana });
    pay(&mut game);
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (cast.origin, cast.method),
        (Zone::Library, CastMethod::Dash)
    );
    assert_eq!(game.counter_count(donor, CounterKind::Shield), 0);
    settle(&mut game);
    assert!(game.keywords(spell).contains(Keywords::HASTE));
}

#[test]
fn a_flash_dash_after_end_step_begins_waits_for_the_following_end_step() {
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(bear, &DASH)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, bear, Zone::Hand);
    let action = dash(&game, spell, PaidCastOrigin::Ordinary);
    game.begin_step(Step::End);
    reject(&mut game, action.clone());

    put(&mut game, P, "Leyline of Anticipation", Zone::Battlefield);
    let turn = game.state.turn;
    indexed_branch(&mut game, action);
    pay(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(spell));
    assert_eq!(game.state.step, Step::End);
    assert_eq!(game.state.turn, turn);

    advance_to_return(&mut game);
    assert!(game.state.turn > turn);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
}
