//! The one Replacement decision carries several different menus and continuations.
use super::*;
use Instruction::*;

// Two independent replacement sources make the ordering a real choice.
macro_rules! provider {
    ($spec:expr) => {{
        const SPEC: ReplacementSpec = $spec;
        const RULES: CardRules = CardRules {
            static_groups: &[StaticAbilityGroup {
                line: 0,
                first_layer: AbilityLayer::Rule,
                fragments: &[StaticAbilityFragment::Replacement(0, SPEC)],
            }],
            extras: &CardExtras {
                opening_hand_battlefield: true,
                ..CardExtras::EMPTY
            },
            ..opener(2, 4)
        };
        &RULES
    }};
}

fn pair<'a>(
    audit: &'a mut Audit,
    rules: &'static CardRules,
    effect: &'static CardRules,
) -> Trial<'a> {
    Deal::new(&["Grizzly Bears", "Bear Cub", "Opt"])
        .rules("Grizzly Bears", rules)
        .rules("Bear Cub", rules)
        .rules("Opt", effect)
        .start(audit)
}

#[track_caller]
fn view(t: &Trial<'_>, kind: &str) -> ReplacementChoiceView {
    assert_eq!(t.kind(), K::Replacement);
    assert_eq!(t.game().actor(), Some(P0));
    let view = t.game().observe(P0).replacement_choice.unwrap();
    assert_eq!(view.kind, kind);
    view
}

#[track_caller]
fn choose_second(t: &mut Trial<'_>, kind: &str) {
    let choices = view(t, kind).effects;
    assert_eq!(choices.len(), 2);
    assert_ne!(choices[0].source, choices[1].source);
    t.act(Action::ChooseReplacement {
        source: choices[1].source,
        ability: choices[1].ability,
    });
}

pub(super) fn exercise(audit: &mut Audit) {
    dom_black_red::exercise_replacements(audit);
    counters(audit);
    regeneration(audit);
    entrant_counters(audit);
    player_counters(audit);
    proliferate(audit);
    connive(audit);
    tokens(audit);
    sequential_investigations(audit);
    optional_tokens(audit);
    combat_damage(audit);
    split_damage_prevention(audit);
    instant_protection_and_a_shield(audit);
}

fn counters(audit: &mut Audit) {
    const PUT: CardRules =
        on_creature(&[
            const { Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1) },
        ]);
    let double =
        provider!(ReplacementSpec::ControlledCreatureCountersPlacedByController { factor: 2 });
    let mut t = pair(audit, double, &PUT);
    let id = t.id("Grizzly Bears");
    t.cast("Opt", Some(Target::Card(id)));
    t.pass();
    choose_second(&mut t, "Counters");
    assert_eq!(t.game().counter_count(id, CounterKind::PlusOne), 4);
}

fn regeneration(audit: &mut Audit) {
    const BEAR: CardRules = CardRules {
        activated: &[ability(&[Regenerate(Subject::Source)])],
        ..opener(2, 2)
    };
    const SHIELD: CardRules = on_creature(&[Instruction::put_counters(
        Subject::Targets,
        CounterKind::Shield,
        1,
    )]);
    const DESTROY: CardRules = on_creature(&[Instruction::DESTROY]);
    let mut t = Deal::new(&["Grizzly Bears", "Opt", "Shock", "Unsummon"])
        .rules("Grizzly Bears", &BEAR)
        .rules("Opt", &SHIELD)
        .rules("Shock", &DESTROY)
        .rules("Unsummon", &DESTROY)
        .start(audit);
    let id = t.id("Grizzly Bears");
    let exact = t.game().object_ref(id);
    for _ in 0..2 {
        t.activate("Grizzly Bears", 0);
        t.pass();
    }
    t.cast("Opt", Some(Target::Card(id)));
    t.pass();
    let regen = ZoneReplacementKind::Regeneration {
        source: Some(exact),
        controller: P0,
    };
    for (name, effect) in [
        ("Shock", regen),
        ("Unsummon", ZoneReplacementKind::DestructionShield),
    ] {
        t.cast(name, Some(Target::Card(id)));
        t.pass();
        assert_eq!(t.kind(), K::ZoneReplacement);
        let view = t.game().observe(P0).zone_replacement_choice.unwrap();
        assert_eq!(
            view.choices,
            [ZoneReplacementKind::DestructionShield, regen]
        );
        assert!(t.game().observe(P1).zone_replacement_choice.is_none());
        t.act(Action::ChooseZoneReplacement { effect });
        assert_eq!(t.game().object_ref(id), exact);
        assert!(t.game().object_view(id).tapped);
        assert_eq!(t.game().observe(P1).regeneration_shields.len(), 1);
    }
    assert_eq!(t.game().counter_count(id, CounterKind::Shield), 0);
}

fn entrant_counters(audit: &mut Audit) {
    const ADD: ReplacementSpec = ReplacementSpec::SelfCounters {
        kind: CounterKind::PlusOne,
        factor: 1,
        add: 1,
    };
    const ENTRANT: CardRules = CardRules {
        enters: InitialCounters {
            plus_one: 2,
            minus_one: 0,
            stun: 0,
            loyalty: 0,
            lore: 0,
        },
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, ADD)],
        }],
        effect: Effect::Creature(3, 3),
        ..CardRules::EMPTY
    };
    let double =
        provider!(ReplacementSpec::ControlledCreatureCountersPlacedByController { factor: 2 });
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub"])
        .rules("Grizzly Bears", &ENTRANT)
        .rules("Bear Cub", double)
        .start(audit);
    let entrant = t.id("Grizzly Bears");
    let reference = t.game().object_ref(entrant);
    t.resolve("Grizzly Bears");
    let choice = view(&t, "Counters");
    assert_eq!(choice.object, Some(t.game().object_ref(entrant)));
    assert_ne!(choice.object, Some(reference));
    assert_eq!(choice.effects.len(), 2);
    let self_effect = choice
        .effects
        .iter()
        .find(|effect| effect.source == choice.object.unwrap())
        .unwrap();
    t.act(Action::ChooseReplacement {
        source: self_effect.source,
        ability: self_effect.ability,
    });
    assert_eq!(t.game().counter_count(entrant, CounterKind::PlusOne), 6);
}

fn player_counters(audit: &mut Audit) {
    const POISON: CardRules = spell(&[AddPoison(PlayerSet::Controller, 1)]);
    let double = provider!(ReplacementSpec::PlayerCounters {
        kind: PlayerCounterKind::Poison,
        relation: CastRelation::You,
        placed_by: None,
        effects_only: false,
        factor: 2,
        add: 0,
    });
    let mut t = pair(audit, double, &POISON);
    t.resolve("Opt");
    choose_second(&mut t, "PlayerCounters");
    assert_eq!(t.game().observe(P0).players[0].poison_counters, 4);
}

fn proliferate(audit: &mut Audit) {
    const SPREAD: CardRules = spell(&[
        AddPoison(PlayerSet::Controller, 1),
        Proliferate(AmountValue::Fixed(1)),
    ]);
    let double = provider!(ReplacementSpec::Proliferate {
        relation: CastRelation::You,
        factor: 2,
        add: 0,
    });
    let mut t = pair(audit, double, &SPREAD);
    t.resolve("Opt");
    choose_second(&mut t, "Proliferate");
    for _ in 0..4 {
        assert_eq!(t.kind(), K::Proliferate);
        t.act(Action::FinishProliferate);
    }
    assert_eq!(t.kind(), K::Priority);
}

fn connive(audit: &mut Audit) {
    const LOOT: CardRules = on_creature(&[const { Instruction::connive(Subject::Targets, 1) }]);
    let mut t = pair(audit, provider!(ReplacementSpec::ConniveDraw), &LOOT);
    t.cast("Opt", Some(t.target("Grizzly Bears")));
    let before = t.game().observe(P0).players[0].library_count;
    t.pass();
    choose_second(&mut t, "Connive");
    assert_eq!(t.game().observe(P0).players[0].library_count, before - 3);
    t.first(K::EffectDiscard);
}

fn tokens(audit: &mut Audit) {
    const CREATE: CardRules = spell(&[Instruction::create_tokens(Card::DrakeToken, 1)]);
    let double = provider!(ReplacementSpec::DoubleTokens { effects_only: true });
    let mut t = pair(audit, double, &CREATE);
    t.resolve("Opt");
    choose_second(&mut t, "Tokens");
    assert_eq!(t.game().controlled_token_ids(P0).count(), 4);
}

fn sequential_investigations(audit: &mut Audit) {
    const CLUE: Card = Card::from_catalogue_id(5296);
    const PRODUCE: CardRules = spell(&[
        Instruction::create_tokens(CLUE, 1),
        Instruction::investigate(CLUE, 0),
        Instruction::investigate(CLUE, 2),
    ]);
    const OBSERVER: CardRules = CardRules {
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::FirstInvestigateThisTurn,
            &[Instruction::investigate(CLUE, 1)],
        )],
        ..opener(1, 3)
    };
    let add_clue = provider!(ReplacementSpec::AddToken(CLUE));
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub", "Serra Angel", "Opt"])
        .rules("Grizzly Bears", add_clue)
        .rules("Bear Cub", add_clue)
        .rules("Serra Angel", &OBSERVER)
        .rules("Opt", &PRODUCE)
        .start(audit);
    t.resolve("Opt");

    // A plain Clue and a zero instruction leave the first event available.
    choose_second(&mut t, "Tokens");
    assert_eq!(t.game().controlled_token_ids(P0).count(), 3);
    assert!(!t.game().state.players[P0.index()].turn_facts.investigated);
    assert_eq!(view(&t, "Tokens").tokens[0].amount, 1);

    choose_second(&mut t, "Tokens");
    assert_eq!(t.game().controlled_token_ids(P0).count(), 6);
    assert!(t.game().state.players[P0.index()].turn_facts.investigated);
    assert_eq!(view(&t, "Tokens").tokens[0].amount, 1);

    choose_second(&mut t, "Tokens");
    assert_eq!(t.game().controlled_token_ids(P0).count(), 9);
    t.pass();
    choose_second(&mut t, "Tokens");
    assert_eq!(t.game().controlled_token_ids(P0).count(), 12);
    assert!(t.game().state.stack.is_empty());
    assert!(t.game().state.pending_triggers.is_empty());
}

fn optional_tokens(audit: &mut Audit) {
    let name = "Jinnie Fay, Jetmir's Second";
    let mut t = Deal::new(&[name, "Stimulus Package"]).start(audit);
    t.announce(name);
    t.finish_payment();
    t.pass();
    t.resolve("Stimulus Package");
    t.pass();
    assert!(!view(&t, "TokensOptional").tokens.is_empty());
    assert!(
        t.game()
            .legal_actions()
            .contains(&Action::ChooseOptional { accept: false })
    );
    t.pick(|a| matches!(a, Action::ChooseToken { .. }));
    assert_eq!(t.game().controlled_token_ids(P0).count(), 2);
}

// Two blockers hit the same shielded attacker simultaneously. The controller
// first orders the events, then chooses between the shield and the permanent's
// own prevention effect. Using the shield prevents both hits together.
fn combat_damage(audit: &mut Audit) {
    const BLOCKER: CardRules = opener(1, 4);
    const SHIELD: CardRules = on_creature(&[Instruction::put_counters(
        Subject::Targets,
        CounterKind::Shield,
        1,
    )]);
    let mut t = Deal::new(&["Grizzly Bears", "Opt"])
        .other(&["Hill Giant", "Bear Cub"])
        .rules(
            "Grizzly Bears",
            provider!(ReplacementSpec::PreventAllDamageToSelf),
        )
        .rules("Hill Giant", &BLOCKER)
        .rules("Bear Cub", &BLOCKER)
        .rules("Opt", &SHIELD)
        .start(audit);
    let attacker = t.id("Grizzly Bears");
    t.cast("Opt", Some(Target::Card(attacker)));
    t.pass();
    assert_eq!(t.game().counter_count(attacker, CounterKind::Shield), 1);
    t.until(K::Attackers);
    t.act(Action::Attack { card: attacker });
    t.act(Action::FinishAttackers);
    t.until(K::Blockers);
    for name in ["Hill Giant", "Bear Cub"] {
        t.act(Action::Block {
            blocker: t.id(name),
            attacker,
        });
    }
    t.act(Action::FinishBlockers);
    t.until(K::Damage);
    t.first(K::Damage);
    let order = view(&t, "DamageEvent").damage_event_order;
    assert_eq!(order.len(), 2);
    t.act(Action::ChooseDamageEvent {
        index: order[1].index,
    });
    assert_eq!(
        view(&t, "Damage").damage.unwrap().target,
        Target::Card(attacker)
    );
    t.act(Action::ChooseDamagePrevention {
        source: t.game().object_ref(attacker),
        prevention: DamagePreventionKind::ShieldCounter,
    });
    assert_eq!(t.game().counter_count(attacker, CounterKind::Shield), 0);
    assert_eq!(t.game().object_view(attacker).damage, 0);
}

// A two-point shield can stop either hit or one point of each.
fn split_damage_prevention(audit: &mut Audit) {
    const ATTACKER: CardRules = opener(2, 6);
    const BLOCKER: CardRules = opener(2, 4);
    const SHIELD: CardRules = on_creature(&[PreventNextDamageToTarget {
        amount: AmountValue::Fixed(2),
    }]);
    let mut t = Deal::new(&["Grizzly Bears", "Opt"])
        .other(&["Hill Giant", "Bear Cub"])
        .rules("Grizzly Bears", &ATTACKER)
        .rules("Hill Giant", &BLOCKER)
        .rules("Bear Cub", &BLOCKER)
        .rules("Opt", &SHIELD)
        .start(audit);
    let attacker = t.id("Grizzly Bears");
    t.cast("Opt", Some(Target::Card(attacker)));
    t.pass();
    t.until(K::Attackers);
    t.act(Action::Attack { card: attacker });
    t.act(Action::FinishAttackers);
    t.until(K::Blockers);
    for name in ["Hill Giant", "Bear Cub"] {
        t.act(Action::Block {
            blocker: t.id(name),
            attacker,
        });
    }
    t.act(Action::FinishBlockers);
    t.until(K::Damage);
    t.first(K::Damage);
    let order = view(&t, "DamageEvent").damage_event_order;
    assert_eq!(order.len(), 2);
    t.act(Action::ChooseDamageEvent {
        index: order[0].index,
    });
    let shields = view(&t, "Damage").damage_preventions;
    assert_eq!(shields.len(), 2);
    let split = shields
        .iter()
        .find(|v| {
            matches!(
                v.kind,
                DamagePreventionKind::RecipientThisTurn { amount: 1, .. }
            )
        })
        .unwrap();
    let action = Action::ChooseDamagePrevention {
        source: split.source,
        prevention: split.kind,
    };
    assert_eq!(
        serde_json::from_value::<Action>(serde_json::to_value(&action).unwrap()).unwrap(),
        action
    );
    t.act(action);
    assert_eq!(t.game().object_view(attacker).damage, 2);
    assert!(t.game().observe(P0).creature_damage_shields.is_empty());
}

fn instant_protection_and_a_shield(audit: &mut Audit) {
    const PROTECTED: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ProtectionFrom(
                ProtectionQuality::Instants,
            )],
        }],
        ..opener(2, 4)
    };
    const SHIELD: CardRules = on_creature(&[Instruction::put_counters(
        Subject::Targets,
        CounterKind::Shield,
        1,
    )]);
    // Use untargeted spell damage to reach the prevention choice through play.
    const SWEEP: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::damage_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter::CREATURE]),
                AmountValue::Fixed(2),
            )],
        ),
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Grizzly Bears", "Strangle", "Opt"])
        .rules("Grizzly Bears", &PROTECTED)
        .rules("Strangle", &SHIELD)
        .rules("Opt", &SWEEP)
        .start(audit);
    let bear = t.id("Grizzly Bears");
    t.cast("Strangle", Some(Target::Card(bear)));
    t.pass();
    assert_eq!(t.game().counter_count(bear, CounterKind::Shield), 1);
    t.resolve("Opt");

    let prevention = DamagePreventionKind::ProtectionFrom(ProtectionQuality::Instants);
    let choice = view(&t, "Damage");
    assert!(
        choice
            .damage_preventions
            .iter()
            .any(|row| row.kind == DamagePreventionKind::ShieldCounter)
    );
    let source = choice
        .damage_preventions
        .iter()
        .find(|row| row.kind == prevention)
        .unwrap()
        .source;
    let action = Action::ChooseDamagePrevention { source, prevention };
    assert_eq!(
        serde_json::from_value::<Action>(serde_json::to_value(&action).unwrap()).unwrap(),
        action
    );
    t.act(action);
    assert_eq!(t.game().counter_count(bear, CounterKind::Shield), 1);
    assert_eq!(t.game().object_view(bear).damage, 0);
}
