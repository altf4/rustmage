//! Event snapshots, optional payments and resolution order for Eldraine's shared rules.
use crate::eld::{aim, branch};
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

const ADD: Instruction = Instruction::PutCounters {
    subject: Subject::Source,
    kind: CounterKind::PlusOne,
    amount: 1,
};
const COLOR_ENTRY: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherFilteredEntersYou(EntryPredicate::CreatureWithColor(
            ChoiceColor::Green,
        )),
        targets: TargetPlan::NONE,
        program: &[
            ADD,
            Instruction::IfEnteringPowerGreaterThanSource { skip: 1 },
            ADD,
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn colored_entry_compares_live_or_departed_power_after_the_first_counter() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &COLOR_ENTRY)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let observer = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let white = put(&mut g, p, "Novice Inspector", Zone::Hand);
    cast(&mut g, white, None);
    settle(&mut g);
    assert_eq!(stats(&g, observer), (1, 1));

    let green = put(&mut g, p, "Bear Cub", Zone::Hand);
    cast(&mut g, green, None);
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    let mut equal = g.clone();
    settle(&mut equal);
    assert_eq!(stats(&equal, observer), (2, 2));

    let boost = put(&mut g, p, "Giant Growth", Zone::Hand);
    cast(&mut g, boost, Some(Target::Card(green)));
    passes(&mut g);
    assert_eq!(stats(&g, green), (5, 5));
    let mut departed = g.clone();
    departed.move_object(green, Zone::Exile);
    departed.move_object(green, Zone::Battlefield);
    for game in [&mut g, &mut departed] {
        settle(game);
        assert_eq!(stats(game, observer), (3, 3));
    }
}

const GRAVE_GAIN: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::LifeGained {
                first_only: true,
                own_turn: false,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn graveyard_life_observers_track_the_first_event_and_exact_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GRAVE_GAIN)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let observer = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let other = put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
    let spell = put(&mut g, p, "Revitalize", Zone::Hand);
    cast(&mut g, spell, None);
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    let mut stale = g.clone();
    stale.move_object(observer, Zone::Exile);
    stale.move_object(observer, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(observer).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(observer).zone, Zone::Hand);
    assert_eq!(g.object_view(other).zone, Zone::Graveyard);
    g.move_object(observer, Zone::Graveyard);
    let second = put(&mut g, p, "Revitalize", Zone::Hand);
    cast(&mut g, second, None);
    settle(&mut g);
    assert_eq!(g.object_view(observer).zone, Zone::Graveyard);
}

const OFFER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeAsCost,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 16,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 2,
                optional_skip: Some(2),
            },
            Instruction::GainLife(PlayerSet::Controller, 5),
            Instruction::Skip(1),
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn optional_noncreature_payment_is_exact_and_committed_as_one_batch() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &OFFER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let one = put(&mut g, p, "Prophetic Prism", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Prophetic Prism", Zone::Battlefield);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    let life = g.state.players[p.index()].life;
    let mut short = g.clone();
    cast(&mut short, spell, None);
    settle(&mut short);
    assert_eq!(short.state.players[p.index()].life, life + 1);
    assert_eq!(short.object_view(one).zone, Zone::Battlefield);

    let two = put(&mut g, p, "Prophetic Prism", Zone::Battlefield);
    cast(&mut g, spell, None);
    passes(&mut g);
    let select = |card| Action::ChooseEffectObject {
        object: g.object_ref(card),
    };
    let choices = [select(one), select(two), select(other)];
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    settle(&mut decline);
    assert_eq!(decline.state.players[p.index()].life, life + 1);
    reject(&mut g, choices[2].clone());
    branch(&mut g, choices[0].clone());
    assert_eq!(g.object_view(one).zone, Zone::Battlefield);
    reject(&mut g, choices[0].clone());
    branch(&mut g, choices[1].clone());
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, life + 5);
    for card in [one, two] {
        assert_eq!(decline.object_view(card).zone, Zone::Battlefield);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
}

const CONTROLLED: CreatureFilter = CreatureFilter {
    relation: 0,
    other: false,
    subtype: None,
    keyword: Keywords::NONE,
    attacking: false,
    tokens: None,
    artifact: false,
};

const RESTRICTION: CombatRestriction = CombatRestriction {
    subject: Subject::Source,
    attack: true,
    block: false,
    unless: Some(StepGuard::ControlsCreatureWithStats {
        power: 1,
        toughness: 1,
    }),
};
const RESTRICTIONS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CombatRestriction(0, RESTRICTION)],
}];
const RESTRICTED: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: RESTRICTIONS,
    extras: &CardExtras {
        static_ability_groups: RESTRICTIONS,
        combat_restriction: Some(RESTRICTION),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const CONDITIONAL: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfAttacksOrBlocks,
            guard: StepGuard::ControlsOtherCreatureWithoutSubtype("Human"),
        },
        targets: TargetPlan::NONE,
        program: &[ADD],
    }],
    ..CardRules::EMPTY
};

fn start_combat(g: &mut Game) {
    g.state.pending = Pending::Attackers;
    g.state.step = Step::Attackers;
}

#[test]
fn attack_gate_uses_current_stats_and_intervening_guard_rechecks_other_creatures() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &RESTRICTED),
        (Card::GrizzlyBears, &CONDITIONAL),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let big = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    put(&mut g, p, "Novice Inspector", Zone::Battlefield);
    put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let small = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let mut bigger = g.clone();
    bigger.add_counter(small, CounterKind::PlusOne, 1);
    start_combat(&mut bigger);
    reject(&mut bigger, Action::Attack { card: big });

    start_combat(&mut g);
    act(&mut g, Action::Attack { card: big });
    act(&mut g, Action::Attack { card: small });
    act(&mut g, Action::FinishAttackers);
    assert_eq!(g.state.stack.len(), 1);
    let mut removed = g.clone();
    removed.move_object(big, Zone::Graveyard);
    settle(&mut removed);
    assert_eq!(stats(&removed, small), (1, 1));
    settle(&mut g);
    assert_eq!(stats(&g, small), (2, 2));
    assert_eq!(g.state.attackers.len(), 2);
}

const BIND_ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        generic: 1,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: one(TargetRule::Creature),
    program: &[Instruction::RequireTargetBlockSource],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
const BIND: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[BIND_ABILITY],
    ..CardRules::EMPTY
};

fn pay_activation(g: &mut Game, card: CardId, target: CardId) {
    act(
        g,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    aim(g, Target::Card(target));
    pay(g);
}

#[test]
fn must_block_uses_the_exact_source_and_respects_evasion() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BIND)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    pay_activation(&mut g, attacker, blocker);
    let mut stale = g.clone();
    stale.move_object(attacker, Zone::Exile);
    stale.move_object(attacker, Zone::Battlefield);
    stale.state.objects[attacker as usize].summoning_sick = false;
    let mut evasion = g.clone();
    evasion.add_counter(attacker, CounterKind::Flying, 1);
    for (game, forced) in [(&mut stale, false), (&mut evasion, false), (&mut g, true)] {
        settle(game);
        start_combat(game);
        for card in [attacker, other] {
            act(game, Action::Attack { card });
        }
        act(game, Action::FinishAttackers);
        passes(game);
        let alternate = Action::Block {
            blocker,
            attacker: other,
        };
        if forced {
            reject(game, Action::FinishBlockers);
            reject(game, alternate);
            branch(game, Action::Block { attacker, blocker });
        } else {
            act(game, alternate);
        }
        act(game, Action::FinishBlockers);
    }
}

const DAMAGE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Creatures {
                filter: CONTROLLED,
                qualification: DamageQualification::WithoutSubtype("Human"),
            },
            combat_only: true,
            opponent_only: false,
            one_or_more: true,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const GROUP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrantCreaturesWithoutSubtype {
                filter: CreatureFilter {
                    attacking: true,
                    ..CONTROLLED
                },
                subtype: "Human",
                keywords: Keywords::TRAMPLE,
            },
            Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::GreatestCreaturePowerWithoutSubtype {
                    filter: CONTROLLED,
                    subtype: "Human",
                },
            ),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn exclusions_use_characteristics_at_resolution_and_each_combat_damage_event() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DAMAGE), (Card::Shock, &GROUP)]);
    for bears in [false, true] {
        let p = Player::P0;
        let mut g = scenario(p);
        let observer = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let human = put(&mut g, p, "Three Tree Mascot", Zone::Battlefield);
        g.add_counter(human, CounterKind::PlusOne, 4);
        let duo = [0; 2].map(|_| put(&mut g, p, "Bear Cub", Zone::Battlefield));
        start_combat(&mut g);
        act(&mut g, Action::Attack { card: human });
        if bears {
            for card in duo {
                act(&mut g, Action::Attack { card });
            }
        }
        act(&mut g, Action::FinishAttackers);
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, spell, None);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, 23);
        for id in [observer, human] {
            assert!(!g.keywords(id).contains(Keywords::TRAMPLE));
        }
        for id in duo {
            assert_eq!(g.keywords(id).contains(Keywords::TRAMPLE), bears);
        }
        passes(&mut g);
        act(&mut g, Action::FinishBlockers);
        passes(&mut g);
        assert_eq!(g.state.stack.len(), usize::from(bears));
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, if bears { 24 } else { 23 });
    }
}

const PROTECTED_COPY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        program: &[
            Instruction::CopyTargetOntoSourceUntilEnd(&CopyExceptions::NONE),
            Instruction::PreventDamageToSourceThisTurn,
        ],
        ..BIND_ABILITY
    }],
    ..CardRules::EMPTY
};

#[test]
fn damage_shield_follows_the_copy_across_control_but_never_across_zone_changes() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROTECTED_COPY)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let original = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    pay_activation(&mut g, source, original);
    settle(&mut g);
    assert_eq!(stats(&g, source), (3, 3));
    let mut blink = g.clone();
    blink.move_object(source, Zone::Exile);
    blink.move_object(source, Zone::Battlefield);
    let mut steal = g.clone();
    steal.change_controller(steal.object_ref(source), p.other());
    let mut prohibited = g.clone();
    prohibited.state.damage_prevention_prohibited = true;
    for (game, who, damage) in [
        (&mut g, original, 2),
        (&mut steal, source, 0),
        (&mut prohibited, source, 2),
    ] {
        let spell = put(game, p, "Shock", Zone::Hand);
        cast(game, spell, Some(Target::Card(who)));
        settle(game);
        assert_eq!(game.object_view(who).damage, damage);
    }
    let spell = put(&mut blink, p, "Shock", Zone::Hand);
    cast(&mut blink, spell, Some(Target::Card(source)));
    settle(&mut blink);
    assert_eq!(blink.object_view(source).zone, Zone::Graveyard);
    g.finish_cleanup();
    assert_eq!(stats(&g, source), (2, 2));
    assert!(g.observe(p).creature_damage_shields.is_empty());
}
