//! BNG spell-source damage, prevention, draw restrictions and choices.
use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn spell_damage_observers_follow_a_resolved_instant_instead_of_the_prevented_spell() {
    let mut game = scenario(Q);
    let phoenix = put(&mut game, P, "Bloodfeather Phoenix", Zone::Graveyard);
    put(&mut game, Q, "Bloodfeather Phoenix", Zone::Graveyard);
    let shock = put(&mut game, Q, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(P)));
    act(&mut game, Action::Pass);
    let palm = put(&mut game, P, "Deflecting Palm", Zone::Hand);
    cast(&mut game, palm, None);
    passes(&mut game);
    let source = game.object_ref(shock);
    act(&mut game, Action::ChooseDamageSource { source });
    assert_eq!(game.object_view(palm).zone, Zone::Graveyard);
    passes(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.state.stack.len(), 1, "only Palm damaged an opponent");
    passes(&mut game);
    assert_eq!(game.observe(P).resolution_payment.unwrap().payer, P);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(phoenix).zone, Zone::Battlefield);
}

const LIMIT: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::DrawLimit(1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn draw_cap_counts_prior_draws_and_releases_only_players_without_another_limit() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &LIMIT)]);
    for active in [P, Q] {
        let mut game = scenario(active);
        game.draw(active.other());
        let cap = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
        assert!(game.draw_amount_prohibited(active, 2));
        assert!(!game.draw_amount_prohibited(active, 1));
        assert!(game.draws_prohibited(active.other()));
        let spell = put(&mut game, active, "Divination", Zone::Hand);
        cast(&mut game, spell, None);
        settle(&mut game);
        game.draw(active.other());
        for player in [P, Q] {
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
            assert_eq!(game.state.players[player.index()].library.len(), 7);
        }
        put(&mut game, P, "Narset, Parter of Veils", Zone::Battlefield);
        game.move_object(cap, Zone::Graveyard);
        for player in [P, Q] {
            game.draw(player);
        }
        assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
        assert_eq!(game.state.players[Q.index()].cards_drawn_this_turn, 1);
    }
}

const NAME_GROUP: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::GrowTargetCreatureNameGroup(-3, -3)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn one_target_samples_its_name_on_resolution_across_controllers_including_hexproof() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &NAME_GROUP)]);
    let mut game = scenario(P);
    let target = put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    let protected = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    game.state.objects[protected as usize].gained_keywords = Keywords::HEXPROOF;
    let other = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let spell = spawn(&mut game, P, Card::Shock, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    let mut invalid = game.clone();
    invalid.move_object(target, Zone::Exile);
    settle(&mut invalid);
    assert_eq!(stats(&invalid, protected), (0, 5));
    let before = put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    settle(&mut game);
    let after = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    for id in [target, protected, before] {
        assert_eq!(stats(&game, id), (-3, 2));
    }
    assert_eq!(stats(&game, after), (0, 5));
    assert_eq!(stats(&game, other), (3, 3));
    game.state.step = Step::End;
    game.give_priority();
    passes(&mut game);
    assert_eq!(stats(&game, protected), (0, 5));
}

const FIRE: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledInstantSorceryDamagesOpponent,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::damage_amount(AmountValue::DamageEventAmount)],
    }],
    ..CardRules::EMPTY
};
const DELAYED: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::damage(2),
            Instruction::TriggerWhenTargetDiesThisTurn(0),
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::damage_players(PlayerSet::EventPlayer, 3)],
    )],
    ..CardRules::EMPTY
};

#[test]
fn delayed_damage_keeps_the_spell_as_source_and_the_amount_reaches_the_damaged_players_creature() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &FIRE), (Card::Shock, &DELAYED)]);
    let mut game = scenario(P);
    let observer = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let recipient = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    let spell = spawn(&mut game, P, Card::Shock, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(victim)));
    passes(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.players[1].life, 20);
    game.move_object(spell, Zone::Exile);
    passes(&mut game);
    assert_eq!(game.state.players[1].life, 17);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(observer),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    let mut invalid = game.clone();
    invalid.move_object(recipient, Zone::Hand);
    settle(&mut invalid);
    assert_eq!(invalid.state.players[1].life, 17);
    settle(&mut game);
    assert_eq!(game.object_view(recipient).damage, 3);
}

const SHIELD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::Any),
        ]),
        &[Instruction::PreventNextDamageToFirstAndDealToSecond(
            AmountValue::Stat(StatValue::Devotion(ChoiceColor::White)),
        )],
    ),
    ..CardRules::EMPTY
};

fn shield(game: &mut Game, recipient: CardId, endpoint: Target) -> CardId {
    let spell = put(game, P, "Defiant Strike", Zone::Hand);
    announce(game, spell, &[Target::Card(recipient), endpoint]);
    spell
}

fn damage(game: &mut Game, dealer: CardId, recipient: CardId, amount: i128, preventable: bool) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(dealer),
        target: Target::Card(recipient),
        amount,
        combat: false,
        preventable,
    }]);
    game.advance_replacements(true);
}

#[test]
fn finite_prevention_tracks_each_target_independently_and_does_not_retarget_after_resolution() {
    let _fixture =
        fixture_rules::activate(&[(Card::from_name("Defiant Strike").unwrap(), &SHIELD)]);
    let mut game = scenario(P);
    let friend = put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    let foe = put(&mut game, Q, "Aegis Turtle", Zone::Battlefield);
    let devotion = put(
        &mut game,
        P,
        "Knight of the White Orchid",
        Zone::Battlefield,
    );
    let dealer = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let spell = shield(&mut game, friend, Target::Card(foe));
    let mut invalid = game.clone();
    invalid.move_object(friend, Zone::Exile);
    settle(&mut invalid);
    assert!(invalid.observe(P).prevention_damage_shields.is_empty());
    let mut second = game.clone();
    second.move_object(foe, Zone::Exile);
    settle(&mut second);
    damage(&mut second, dealer, friend, 3, true);
    assert_eq!(second.object_view(friend).damage, 1);
    settle(&mut game);
    let mut blink = game.clone();
    blink.move_object(foe, Zone::Exile);
    blink.move_object(foe, Zone::Battlefield);
    damage(&mut blink, dealer, friend, 1, true);
    assert_eq!(blink.object_view(friend).damage, 0);
    assert_eq!(blink.object_view(foe).damage, 0);
    game.move_object(spell, Zone::Exile);
    game.move_object(devotion, Zone::Graveyard);
    game.state.objects[foe as usize].gained_keywords = Keywords::HEXPROOF;
    damage(&mut game, dealer, friend, 1, false);
    assert_eq!(game.object_view(friend).damage, 1);
    assert_eq!(game.object_view(foe).damage, 0);
    damage(&mut game, dealer, friend, 1, true);
    assert_eq!(game.object_view(foe).damage, 1);
    damage(&mut game, foe, friend, 3, true);
    assert_eq!(game.object_view(friend).damage, 3);
    assert_eq!(game.object_view(foe).damage, 2);
    assert!(game.observe(P).prevention_damage_shields.is_empty());
}

#[test]
fn finite_shield_can_hit_the_protected_creature_and_prevent_its_own_follow_up() {
    let _fixture =
        fixture_rules::activate(&[(Card::from_name("Defiant Strike").unwrap(), &SHIELD)]);
    let mut game = scenario(P);
    let friend = put(&mut game, P, "Aegis Turtle", Zone::Battlefield);
    let dealer = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    shield(&mut game, friend, Target::Player(Q));
    settle(&mut game);
    assert!(game.observe(P).prevention_damage_shields.is_empty());
    put(
        &mut game,
        P,
        "Knight of the White Orchid",
        Zone::Battlefield,
    );
    shield(&mut game, friend, Target::Card(friend));
    settle(&mut game);
    damage(&mut game, dealer, friend, 1, true);
    assert_eq!(game.object_view(friend).damage, 1);
    assert!(game.observe(P).prevention_damage_shields.is_empty());
}
