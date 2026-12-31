//! Additional damage from a resolving spell's prevention effect.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const PREVENT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::PreventOpposingDamageAndMayDealToTargetThisTurn],
    ),
    ..CardRules::EMPTY
};
const DEALER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
    ..CardRules::EMPTY
};

fn protect(game: &mut Game, caster: Player, target: CardId) -> CardId {
    if game.actor() != Some(caster) {
        act(game, Action::Pass);
    }
    let spell = put(game, caster, "Defiant Strike", Zone::Hand);
    cast(game, spell, Some(Target::Card(target)));
    settle(game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    spell
}

fn hit(source: DamageSource, target: Target, amount: i128) -> DamageEvent {
    DamageEvent {
        source,
        target,
        amount,
        combat: true,
        preventable: true,
    }
}

fn deal(game: &mut Game, events: &[DamageEvent]) {
    game.apply_damage_batch(events);
    game.advance_replacements(true);
}

fn offer(game: &Game, player: Player, recipient: CardId, amount: i128) -> DamageEvent {
    assert_eq!(game.actor(), Some(player));
    let view = game.observe(player).replacement_choice.unwrap();
    assert_eq!(view.kind, "OptionalPreventionDamage");
    assert_eq!(view.object, Some(game.object_ref(recipient)));
    let event = view.damage.unwrap();
    assert_eq!(event.source.controller, player);
    assert_eq!(event.amount, amount);
    assert_eq!(event.target, Target::Card(recipient));
    assert!(event.preventable && !event.combat);
    assert!(view.damage_preventions.is_empty());
    event
}

#[test]
fn simultaneous_prevention_totals_actual_hits_and_retains_the_white_spells_lifelink() {
    let spell = Card::from_name("Defiant Strike").unwrap();
    let _fixture = fixture_rules::activate(&[(spell, &PREVENT), (Card::GrizzlyBears, &DEALER)]);
    let mut game = scenario(P);
    let provider = put(&mut game, P, "Radiant Scrollwielder", Zone::Battlefield);
    let dealer = spawn(&mut game, Q, Card::GrizzlyBears, Zone::Battlefield);
    let target = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    let shield = protect(&mut game, P, target);
    let receipt = game.observe(Q).prevention_damage_shields[0];
    assert_eq!(receipt.source.object, shield);
    assert_eq!(receipt.recipient, game.object_ref(target));
    assert!(receipt.source.facts.spell && receipt.from_white_spell);
    assert!(receipt.source.keywords.contains(Keywords::LIFELINK));
    game.move_object(provider, Zone::Exile);
    game.move_object(shield, Zone::Exile);
    // A later entrant is protected. The affected permanents include planeswalkers.
    let walker = put(
        &mut game,
        P,
        "Chandra, Torch of Defiance",
        Zone::Battlefield,
    );
    game.set_counters(walker, Counters::of(CounterKind::Loyalty, 4));
    let source = game.damage_source(dealer);
    deal(
        &mut game,
        &[
            hit(source, Target::Player(P), 1),
            hit(source, Target::Card(walker), 2),
        ],
    );
    let event = offer(&game, P, target, 3);
    assert_eq!(event.source, receipt.source);
    assert!(!event.source.keywords.contains(Keywords::DEATHTOUCH));
    assert_eq!(game.state.players[0].life, 20);
    assert_eq!(game.state.players[1].life, 20);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
    let before = game.snapshot();
    let mut indexed = game.clone();
    let accept = Action::ChooseOptional { accept: true };
    let slot = game
        .legal_actions()
        .iter()
        .position(|a| *a == accept)
        .unwrap();
    indexed.apply_index(P, indexed.revision(), slot).unwrap();
    act(&mut game, accept);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(target).damage, 3);
    assert_eq!(game.state.players[0].life, 23);
    assert_eq!(game.state.players[1].life, 20);
    game.restore(&before).unwrap();
    act(&mut game, Action::ChooseOptional { accept: false });
    assert_eq!(game.object_view(target).damage, 0);
    assert_eq!(game.state.players[0].life, 20);
    assert_eq!(game.state.pending, Pending::Priority);
    deal(&mut game, &[hit(source, Target::Player(P), 2)]);
    offer(&game, P, target, 2);
    act(&mut game, Action::ChooseOptional { accept: false });
    assert_eq!(game.state.pending, Pending::Priority);
}

#[test]
fn illegal_target_at_resolution_cancels_the_shield_but_later_departure_only_stops_damage() {
    let spell = Card::from_name("Defiant Strike").unwrap();
    let _fixture = fixture_rules::activate(&[(spell, &PREVENT)]);
    let mut game = scenario(P);
    let target = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    let source = game.damage_source(target);
    let spell = spawn(&mut game, P, spell, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    let mut fizzle = game.clone();
    fizzle.move_object(target, Zone::Exile);
    settle(&mut fizzle);
    assert!(fizzle.observe(P).prevention_damage_shields.is_empty());
    deal(&mut fizzle, &[hit(source, Target::Player(P), 2)]);
    assert_eq!(fizzle.state.players[0].life, 18);
    settle(&mut game);
    game.state.objects[target as usize].gained_keywords = Keywords::HEXPROOF;
    deal(&mut game, &[hit(source, Target::Player(P), 1)]);
    offer(&game, P, target, 1);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(target).damage, 1);
    game.move_object(target, Zone::Exile);
    game.move_object(target, Zone::Battlefield);
    deal(&mut game, &[hit(source, Target::Player(P), 3)]);
    assert_eq!(game.state.players[0].life, 20);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.object_view(target).damage, 0);
    game.state.step = Step::End;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.observe(P).prevention_damage_shields.is_empty());
}

#[test]
fn live_control_and_competing_prevention_determine_the_amount_and_chooser() {
    let spell = Card::from_name("Defiant Strike").unwrap();
    let _fixture = fixture_rules::activate(&[(spell, &PREVENT)]);
    let mut game = scenario(P);
    let mine = put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let victim = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    protect(&mut game, P, mine);
    let source = game.damage_source(enemy);
    let own_source = game.damage_source(mine);
    deal(
        &mut game,
        &[
            hit(own_source, Target::Player(P), 1),
            DamageEvent {
                preventable: false,
                ..hit(source, Target::Player(P), 2)
            },
            hit(source, Target::Card(victim), 1),
        ],
    );
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.state.players[0].life, 17);
    assert_eq!(game.object_view(victim).damage, 1);
    game.change_controller(game.object_ref(victim), P);
    game.add_counter(victim, CounterKind::Shield, 1);
    deal(&mut game, &[hit(source, Target::Card(victim), 2)]);
    let mut alternative = game.clone();
    let paid = Action::ChooseDamagePrevention {
        source: game.object_ref(victim),
        prevention: DamagePreventionKind::ShieldCounter,
    };
    act(&mut alternative, paid.clone());
    assert_eq!(alternative.state.pending, Pending::Priority);
    assert_eq!(alternative.counter_count(victim, CounterKind::Shield), 0);
    let choice = game
        .legal_actions()
        .into_iter()
        .find(|action| {
            matches!(
                action,
                Action::ChooseDamagePrevention {
                    prevention: DamagePreventionKind::OpposingDamageWithFollowUp(_),
                    ..
                }
            )
        })
        .unwrap();
    assert_eq!(
        serde_json::from_value::<Action>(serde_json::to_value(&choice).unwrap()).unwrap(),
        choice
    );
    act(&mut game, choice);
    offer(&game, P, mine, 2);
    reject(&mut game, paid);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(mine).damage, 2);
    assert_eq!(game.counter_count(victim, CounterKind::Shield), 1);
    assert_eq!(game.object_view(victim).damage, 1);
}

#[test]
fn opposing_shields_make_fresh_optional_events_and_either_player_can_end_the_sequence() {
    let spell = Card::from_name("Defiant Strike").unwrap();
    let _fixture = fixture_rules::activate(&[(spell, &PREVENT)]);
    let mut game = scenario(P);
    let mine = put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    let theirs = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    let first = protect(&mut game, P, theirs);
    let second = protect(&mut game, Q, mine);
    let source = game.damage_source(theirs);
    deal(&mut game, &[hit(source, Target::Player(P), 3)]);
    for _ in 0..3 {
        for (player, target, shield) in [(P, theirs, first), (Q, mine, second)] {
            let event = offer(&game, player, target, 3);
            assert_eq!(event.source.object, shield);
            let mut declined = game.clone();
            act(&mut declined, Action::ChooseOptional { accept: false });
            assert_eq!(declined.state.pending, Pending::Priority);
            assert_eq!(declined.state.players[0].life, 20);
            assert_eq!(declined.object_view(mine).damage, 0);
            assert_eq!(declined.object_view(theirs).damage, 0);
            act(&mut game, Action::ChooseOptional { accept: true });
        }
    }
    act(&mut game, Action::ChooseOptional { accept: false });
    assert!(game.state.replacements.is_none());
}
