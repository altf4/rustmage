//! Controlled color groups, delayed combat returns and turn-long death triggers.
use crate::{activation, flows, forks::branch, passes, pay_if_pending, support::*, target_card};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{
    cards::authored::{CardExtras, CardRules, one},
    cards::*,
    engine::*,
};

const RED: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::ColoredCreaturesYouControl(ChoiceColor::Red),
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 1,
    bonus_toughness: 0,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
const WHITE: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::ColoredCreaturesYouControl(ChoiceColor::White),
    bonus_power: 0,
    bonus_toughness: 1,
    ..RED
};
const ANTHEM: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::LiveBonus(0, RED)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::LiveBonus(1, WHITE)],
        },
    ],
    extras: &CardExtras {
        live_static_effects: &[RED, WHITE],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Red, ChoiceColor::White],
            ))
        },
        &[
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::ExileAndRemember,
            ),
            Instruction::ScheduleStepWithExiledResult {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::Any,
                ability: 0,
            },
        ],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[
            Instruction::ReturnDelayedExiledPermanentsToOwnersRemember,
            Instruction::GrantRememberedCreatures(Keywords::HASTE),
        ],
    )],
    ..CardRules::EMPTY
};

fn check_stats(g: &Game, cases: &[(CardId, i128, i128)]) {
    let observed = g.observe(Q);
    for &(id, power, toughness) in cases {
        assert_eq!(stats(g, id), (power, toughness));
        let object = observed.objects.iter().find(|o| o.id == id).unwrap();
        assert_eq!((object.power, object.toughness), (power, toughness));
    }
}

#[test]
fn colored_bonuses_stack_include_the_provider_and_follow_control_and_color() {
    const CREATURE: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        ..ANTHEM
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &CREATURE)]);
    let mut g = scenario(P);
    let source = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let [red, white, both, neither] =
        [(); 4].map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield));
    let opposing = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let r = 1 << ChoiceColor::Red.index();
    let w = 1 << ChoiceColor::White.index();
    g.set_color_effects(&[red], r, AnimationDuration::EndOfTurn);
    g.set_color_effects(&[white], w, AnimationDuration::EndOfTurn);
    g.set_color_effects(
        &[both, source, opposing],
        r | w,
        AnimationDuration::EndOfTurn,
    );
    check_stats(
        &g,
        &[
            (red, 3, 2),
            (white, 2, 3),
            (both, 3, 3),
            (neither, 2, 2),
            (source, 3, 3),
            (opposing, 2, 2),
        ],
    );
    let second = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    g.set_color_effects(&[both], r, AnimationDuration::EndOfTurn);
    check_stats(
        &g,
        &[(red, 4, 2), (white, 2, 4), (both, 4, 2), (source, 4, 4)],
    );
    g.change_controller(g.object_ref(source), Q);
    check_stats(&g, &[(both, 3, 2), (source, 3, 3), (opposing, 3, 3)]);
    g.remove_abilities_exact(
        &[g.object_ref(second)],
        g.object_ref(source),
        Q,
        AnimationDuration::Permanent,
    );
    check_stats(&g, &[(both, 2, 2), (source, 3, 3), (opposing, 3, 3)]);
}

fn activate_anthem(g: &mut Game, source: CardId) {
    branch(g, activation(source, 0));
    pay_if_pending(g);
    assert_eq!(g.object_view(source).zone, Zone::Exile);
    assert_eq!(g.state.stack.len(), 1);
}

fn bear_token(g: &mut Game) -> CardId {
    let bear = Card::from_catalogue_id(5414);
    g.create_tokens(P, bear, 1, false);
    let tokens = flows::tokens(g, P, bear);
    assert_eq!(tokens.len(), 1);
    tokens[0]
}

#[test]
fn exile_cost_removes_bonuses_before_responses_and_only_exact_group_returns_with_haste() {
    let anthem = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(anthem, &ANTHEM)]);
    let mut g = scenario(P);
    let source = spawn(&mut g, P, anthem, Zone::Battlefield);
    let [doomed, own, moved] = [(); 3].map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield));
    let token = bear_token(&mut g);
    let stolen = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.change_controller(g.object_ref(stolen), P);
    let opposing = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    g.set_color_effects(
        &[doomed],
        1 << ChoiceColor::White.index(),
        AnimationDuration::EndOfTurn,
    );
    g.state.objects[doomed as usize].damage = 2;
    assert_eq!(stats(&g, doomed), (2, 3));
    let original = g.object_ref(own);
    activate_anthem(&mut g, source);
    assert_eq!(g.object_view(doomed).zone, Zone::Graveyard);
    assert_eq!(g.object_ref(own), original);
    let responding = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    passes(&mut g);
    for card in [own, stolen, moved, responding] {
        assert_eq!(g.object_view(card).zone, Zone::Exile);
    }
    assert_eq!(g.object_view(token).zone, Zone::Outside);
    let later = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    passes(&mut g);
    assert_eq!(g.state.step, Step::BeginCombat);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].source.unwrap().id, source);
    g.move_object(moved, Zone::Hand);
    g.move_object(moved, Zone::Exile);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_ne!(g.object_ref(own), original);
    for (card, controller) in [(own, P), (responding, P), (stolen, Q)] {
        let returned = g.object_view(card);
        assert_eq!(
            (returned.zone, returned.controller),
            (Zone::Battlefield, controller)
        );
        assert!(returned.keywords.contains(Keywords::HASTE));
    }
    assert_eq!(g.object_view(source).zone, Zone::Exile);
    assert_eq!(g.object_view(moved).zone, Zone::Exile);
    for card in [later, opposing, land] {
        assert_eq!(g.object_view(card).zone, Zone::Battlefield);
        assert!(!g.keywords(card).contains(Keywords::HASTE));
    }
    flows::advance(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::Attack { card: stolen });
    branch(&mut g, Action::Attack { card: own });
    act(&mut g, Action::FinishAttackers);
    flows::advance(&mut g, |g| {
        g.state.active == Q && g.state.step == Step::BeginCombat
    });
    assert!(g.state.stack.is_empty());
    for card in [own, stolen, responding] {
        assert!(!g.keywords(card).contains(Keywords::HASTE));
    }
}

#[test]
fn next_combat_can_be_an_extra_phase_or_an_opponents_attackless_combat() {
    let anthem = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(anthem, &ANTHEM)]);
    let mut start = scenario(P);
    flows::start_step(&mut start, Step::Main2);
    let source = spawn(&mut start, P, anthem, Zone::Battlefield);
    let creature = put(&mut start, P, "Bear Cub", Zone::Battlefield);
    activate_anthem(&mut start, source);
    passes(&mut start);
    for active in [P, Q] {
        let mut g = start.clone();
        if active == P {
            g.add_combats_after_current_main(1);
        }
        flows::advance(&mut g, |g| g.state.step == Step::BeginCombat);
        assert_eq!(g.state.active, active);
        assert_eq!(g.state.stack.len(), 1);
        assert_eq!(g.state.stack[0].controller, P);
        assert_eq!(g.object_view(creature).zone, Zone::Exile);
        passes(&mut g);
        assert_eq!(g.object_view(creature).zone, Zone::Battlefield);
        assert!(g.keywords(creature).contains(Keywords::HASTE));
        flows::advance(&mut g, |g| g.state.pending == Pending::Attackers);
        branch(&mut g, Action::FinishAttackers);
    }
}

const GRANT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::grant_trigger(0),
        )],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::damage(2)],
    }],
    ..CardRules::EMPTY
};

fn grant(g: &mut Game) {
    let spell = put(g, P, "Opt", Zone::Hand);
    cast(g, spell, None);
    passes(g);
}

#[test]
fn stolen_creature_deals_damage_using_last_controller_lifelink_and_deathtouch() {
    const DEALER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        keywords: Keywords::LIFELINK.union(Keywords::DEATHTOUCH),
        ..CardRules::EMPTY
    };
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &GRANT), (Card::GrizzlyBears, &DEALER)]);
    let mut g = scenario(P);
    let dealer = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    grant(&mut g);
    g.change_controller(g.object_ref(dealer), Q);
    let late = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let second = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let departed = g.object_ref(dealer);
    g.move_object(dealer, Zone::Graveyard);
    g.prepare_triggers();
    assert_eq!(g.actor(), Some(Q));
    reject(&mut g, target_card(other));
    branch(&mut g, target_card(late));
    let trigger = &g.state.stack[0];
    assert_eq!(trigger.controller, Q);
    assert_eq!(trigger.source.unwrap().object, departed);
    assert!(g.observe(P).temporary_abilities.is_empty());
    let mut illegal = g.clone();
    illegal.change_controller(illegal.object_ref(late), Q);
    settle(&mut illegal);
    assert_eq!(illegal.object_view(late).damage, 0);
    assert_eq!(illegal.state.players[Q.index()].life, 20);
    g.move_object(dealer, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.object_view(late).zone, Zone::Graveyard);
    assert_eq!(g.state.players[Q.index()].life, 22);
    assert_eq!(g.state.players[P.index()].life, 20);
    assert!(g.state.stack.is_empty());
    for card in [dealer, second, other] {
        g.move_object(card, Zone::Graveyard);
        assert!(g.state.pending_triggers.is_empty());
    }
}

#[test]
fn simultaneous_deaths_get_one_trigger_per_grant_and_controlled_recipient() {
    const SWEEP: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Destroy,
            )],
        ),
        ..CardRules::EMPTY
    };
    let opt = Card::from_name("Opt").unwrap();
    let sweep = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &GRANT), (sweep, &SWEEP)]);
    let mut g = scenario(P);
    let card = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let token = bear_token(&mut g);
    let [a, b] = [(); 2].map(|_| put(&mut g, Q, "Aegis Turtle", Zone::Battlefield));
    grant(&mut g);
    grant(&mut g);
    assert_eq!(g.observe(Q).temporary_abilities.len(), 4);
    let late = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut g, P, sweep, Zone::Hand);
    cast(&mut g, spell, None);
    passes(&mut g);
    assert_eq!(g.object_view(token).zone, Zone::Outside);
    assert_eq!(g.object_view(late).zone, Zone::Graveyard);
    for target in [a, b, a, b] {
        flows::advance(&mut g, |g| {
            matches!(g.state.pending, Pending::Targets { .. })
        });
        branch(&mut g, target_card(target));
    }
    let mut sources = g
        .state
        .stack
        .iter()
        .map(|item| item.source.unwrap().id)
        .collect::<Vec<_>>();
    sources.sort_unstable();
    assert_eq!(sources, [card, card, token, token]);
    settle(&mut g);
    assert_eq!(g.object_view(a).damage, 4);
    assert_eq!(g.object_view(b).damage, 4);
    assert!(g.observe(P).temporary_abilities.is_empty());
}

#[test]
fn death_grants_are_suppressed_by_later_ability_removal_and_expire_at_cleanup() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &GRANT)]);
    let mut g = scenario(P);
    let [lost, kept] = [(); 2].map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield));
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    grant(&mut g);
    g.remove_abilities_exact(
        &[g.object_ref(lost)],
        g.object_ref(enemy),
        Q,
        AnimationDuration::Permanent,
    );
    g.move_object(lost, Zone::Graveyard);
    assert!(g.state.pending_triggers.is_empty());
    assert_eq!(g.observe(Q).temporary_abilities.len(), 1);
    let mut none = g.clone();
    none.move_object(enemy, Zone::Exile);
    none.move_object(kept, Zone::Graveyard);
    none.prepare_triggers();
    assert_eq!(none.state.pending, Pending::Priority);
    assert!(none.state.stack.is_empty());
    g.finish_cleanup();
    assert!(g.observe(P).temporary_abilities.is_empty());
    g.move_object(kept, Zone::Graveyard);
    assert!(g.state.pending_triggers.is_empty());
}
