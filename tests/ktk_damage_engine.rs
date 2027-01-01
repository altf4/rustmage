//! A chosen source's next hit and the immediate damage after prevention.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const REFLECT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PreventNextChosenSourceDamageAndDealToController],
    ),
    ..CardRules::EMPTY
};
const REDUCE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PreventNextDamageToController(
            AmountValue::Fixed(1),
        )],
    ),
    ..CardRules::EMPTY
};
const REDIRECT: CardRules = CardRules {
    effect: Effect::Creature(3, 7),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::RedirectControlledDamageToSource,
        )],
    }],
    ..CardRules::EMPTY
};

fn shield(game: &mut Game, source: ObjectRef) {
    let spell = put(game, P, "Opt", Zone::Hand);
    cast(game, spell, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    let choice = game.observe(P).damage_source_choice.unwrap();
    assert!(choice.candidates.contains(&source));
    assert_eq!(
        choice.follow_up,
        Some(SourcePreventionFollowUp::DamageToSourceController)
    );
    assert!(game.observe(Q).damage_source_choice.is_none());
    act(game, Action::ChooseDamageSource { source });
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    let shield = &game.observe(Q).chosen_source_shields.unwrap()[0];
    assert_eq!(shield.chosen, DamageSourceRef::Object(source));
    assert_eq!(shield.follow_up, choice.follow_up);
}

fn hit(game: &mut Game, source: DamageSource, target: Target, preventable: bool) {
    game.apply_damage_batch(&[DamageEvent {
        source,
        target,
        amount: 3,
        combat: false,
        preventable,
    }]);
    game.advance_replacements(true);
}

#[test]
fn chosen_hit_uses_the_event_controller_and_no_trigger_or_draw() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &REFLECT)]);
    let mut game = scenario(P);
    let dealer = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let creature = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let object = game.object_ref(dealer);
    shield(&mut game, object);
    let source = game.damage_source(dealer);
    let mut cleanup = game.clone();
    cleanup.state.step = Step::End;
    act(&mut cleanup, Action::Pass);
    act(&mut cleanup, Action::Pass);
    assert!(cleanup.observe(P).chosen_source_shields.is_none());
    hit(&mut game, source, Target::Card(creature), true);
    assert_eq!(game.object_view(creature).damage, 3);
    hit(&mut game, source, Target::Player(P), false);
    assert_eq!(game.state.players[P.index()].life, STARTING_LIFE - 3);
    assert!(game.observe(P).chosen_source_shields.is_some());
    let saved = game.snapshot();
    for controller in [P, Q] {
        game.restore(&saved).unwrap();
        game.change_controller(object, controller);
        let lki = game.damage_source(dealer);
        game.move_object(dealer, Zone::Graveyard);
        game.move_object(dealer, Zone::Battlefield);
        let returned = game.damage_source(dealer);
        hit(&mut game, returned, Target::Player(P), true);
        assert!(game.observe(P).chosen_source_shields.is_some());
        let before = game.state.players[controller.index()].life;
        hit(&mut game, lki, Target::Player(P), true);
        assert_eq!(game.state.players[controller.index()].life, before - 3);
        assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
        assert!(game.observe(P).chosen_source_shields.is_none());
        assert!(game.state.pending_triggers.is_empty());
        assert!(game.state.stack.is_empty());
        let after = game.state.players[P.index()].life;
        hit(&mut game, lki, Target::Player(P), true);
        assert_eq!(game.state.players[P.index()].life, after - 3);
    }
}

#[test]
fn competing_shields_order_the_actual_amount_and_reflected_damage_can_be_redirected() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &REFLECT),
        (Card::from_name("Disenchant").unwrap(), &REDUCE),
        (Card::from_name("Horned Turtle").unwrap(), &REDIRECT),
    ]);
    let mut game = scenario(P);
    let dealer = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let redirect = put(&mut game, Q, "Horned Turtle", Zone::Battlefield);
    let chosen = game.object_ref(dealer);
    shield(&mut game, chosen);
    let reduce = put(&mut game, P, "Disenchant", Zone::Hand);
    cast(&mut game, reduce, None);
    settle(&mut game);
    let source = game.damage_source(dealer);
    hit(&mut game, source, Target::Player(P), true);
    let menu = game.legal_actions();
    let index = menu
        .iter()
        .position(|a| {
            matches!(
                a,
                Action::ChooseDamagePrevention {
                    prevention: DamagePreventionKind::RecipientThisTurn { .. },
                    ..
                }
            )
        })
        .unwrap();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    act(&mut game, menu[index].clone());
    indexed.apply_index(P, indexed.revision(), index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(redirect).damage, 2);
    assert_eq!(game.state.players[P.index()].life, STARTING_LIFE);
    assert_eq!(game.state.players[Q.index()].life, STARTING_LIFE);
    indexed.restore(&saved).unwrap();
    choose(&mut indexed, |a| {
        matches!(
            a,
            Action::ChooseDamagePrevention {
                prevention: DamagePreventionKind::ChosenSource(_),
                ..
            }
        )
    });
    assert_eq!(indexed.object_view(redirect).damage, 3);
}

#[test]
fn choosing_a_spell_on_the_stack_creates_an_immediate_preventable_noncombat_hit() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &REFLECT),
        (Card::from_name("Disenchant").unwrap(), &REDUCE),
    ]);
    let mut game = scenario(P);
    let bolt = put(&mut game, Q, "Shock", Zone::Hand);
    let reduce = put(&mut game, Q, "Disenchant", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, reduce, None);
    settle(&mut game);
    if game.actor() != Some(Q) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, bolt, Some(Target::Player(P)));
    if game.actor() != Some(P) {
        act(&mut game, Action::Pass);
    }
    let source = game.object_ref(bolt);
    shield(&mut game, source);
    assert_eq!(game.state.stack.len(), 1);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.players[P.index()].life, STARTING_LIFE);
    assert_eq!(game.state.players[Q.index()].life, STARTING_LIFE - 1);
    assert!(game.state.stack.is_empty());
    assert!(game.state.pending_triggers.is_empty());
}
