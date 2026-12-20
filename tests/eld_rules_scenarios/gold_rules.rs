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
    let mut blinked = departed.clone();
    blinked.move_object(green, Zone::Battlefield);
    for game in [&mut g, &mut departed] {
        settle(game);
        assert_eq!(stats(game, observer), (3, 3));
    }
    // Reentry generates another trigger. The returning 2/2 earns one counter,
    // and the original entrant's last-known 5 power still earns two.
    settle(&mut blinked);
    assert_eq!(stats(&blinked, observer), (4, 4));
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
    let select = |card| Action::Sacrifice {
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

const BY_GRAVEYARD: &TargetPredicate = &TargetPredicate::ManaValueAtMostControllerGraveyardCards;
const COUNT_TO_COUNTER: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Spell,
            predicate: BY_GRAVEYARD,
        }),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
const COUNT_TO_DESTROY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: BY_GRAVEYARD,
        }),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};

#[test]
fn stack_value_includes_x_and_rechecks_the_spell_controllers_graveyard() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &COUNT_TO_COUNTER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Mockingbird", Zone::Hand);
    let answer = put(&mut g, p.other(), "Shock", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, Action::ChooseX { value: 2 });
    pay(&mut g);
    act(&mut g, Action::Pass);
    for _ in 0..2 {
        put(&mut g, p, "Forest", Zone::Graveyard);
    }
    reject(&mut g, Action::AnnounceCast { card: answer });
    let threshold = put(&mut g, p, "Forest", Zone::Graveyard);
    act(&mut g, Action::AnnounceCast { card: answer });
    branch(
        &mut g,
        Action::ChooseTarget {
            target: Target::Spell(spell),
        },
    );
    pay(&mut g);
    let mut shrunk = g.clone();
    shrunk.move_object(threshold, Zone::Exile);
    passes(&mut shrunk);
    assert_eq!(shrunk.object_view(spell).zone, Zone::Stack);
    passes(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn stack_copy_uses_its_mana_value_and_exact_stack_identity() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &COUNT_TO_COUNTER)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Bear Cub", Zone::Hand);
    let copy = put(&mut g, p, "Double Major", Zone::Hand);
    let answer = put(&mut g, p.other(), "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    cast(&mut g, copy, Some(Target::Spell(spell)));
    passes(&mut g);
    let top = g.state.stack.last().unwrap();
    assert!(top.is_copy);
    let id = top.id;
    act(&mut g, Action::Pass);
    reject(&mut g, Action::AnnounceCast { card: answer });
    put(&mut g, p, "Forest", Zone::Graveyard);
    cast(&mut g, answer, Some(Target::Stack(id)));
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.object_view(spell).zone, Zone::Stack);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
}

#[test]
fn permanent_value_checks_the_current_controller_at_both_times() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &COUNT_TO_DESTROY)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let creature = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    for _ in 0..2 {
        put(&mut g, p.other(), "Forest", Zone::Graveyard);
    }
    reject(&mut g, Action::AnnounceCast { card: spell });
    g.change_controller(g.object_ref(creature), p.other());
    cast(&mut g, spell, Some(Target::Card(creature)));
    let mut changed = g.clone();
    changed.change_controller(changed.object_ref(creature), p);
    settle(&mut changed);
    assert_eq!(changed.object_view(creature).zone, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
}

const KEEP_CAST: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::ExileNonlandFromRevealedHandOrGraveyard,
            Instruction::GrantExiledResultAnyColorCastWhileExiled,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn exile_permission_tracks_the_exact_pick_and_color_flexibility_across_turns() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &KEEP_CAST)]);
    let p = Player::P0;
    let mut initial = scenario(p);
    let spell = put(&mut initial, p, "Divination", Zone::Hand);
    let land = put(&mut initial, p.other(), "Island", Zone::Hand);
    let hand = put(&mut initial, p.other(), "Shock", Zone::Hand);
    let grave = put(&mut initial, p.other(), "Shock", Zone::Graveyard);
    cast(&mut initial, spell, Some(Target::Player(p.other())));
    assert!(
        !initial
            .observe(p)
            .known_hand
            .contains(&initial.object_ref(hand))
    );
    passes(&mut initial);
    assert!(
        initial
            .observe(p)
            .known_hand
            .contains(&initial.object_ref(hand))
    );
    let card = |id| Action::ChooseHandCard {
        object: Some(initial.object_ref(id)),
    };
    for id in [hand, grave] {
        let mut g = initial.clone();
        reject(&mut g, card(land));
        reject(&mut g, Action::ChooseHandCard { object: None });
        branch(&mut g, card(id));
        settle(&mut g);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        g.finish_cleanup();
        let grants = g.observe(p).exile_permissions;
        assert_eq!(grants.len(), 1);
        assert_eq!(grants[0].object, g.object_ref(id));
        assert_eq!(grants[0].expiry, ExilePlayExpiry::WhileExiled);
        assert_eq!(grants[0].player, p);
        assert!(grants[0].cast_only && grants[0].spend_any_color && !grants[0].spend_any_mana);
        let play = Action::AnnounceExile { card: id };
        g.state.players[p.other().index()].mana = [1; 6];
        reject(&mut g, play.clone());
        act(&mut g, Action::Pass);
        g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
        let mut stale = g.clone();
        stale.move_object(id, Zone::Graveyard);
        stale.move_object(id, Zone::Exile);
        reject(&mut stale, play.clone());
        branch(&mut g, play);
        aim(&mut g, Target::Player(p.other()));
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert_eq!(g.state.players[p.other().index()].life, 18);
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        assert!(g.observe(p).exile_permissions.is_empty());
    }
}

const fn random_mode(text: &'static str, program: &'static [Instruction]) -> SpellMode {
    SpellMode {
        text,
        targets: TargetPlan::NONE,
        program,
    }
}

const ROLL_ON_ENTRY: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ModalRandom(&[
            random_mode("One", &[Instruction::GainLife(PlayerSet::Controller, 1)]),
            random_mode("Two", &[Instruction::GainLife(PlayerSet::Controller, 2)]),
            random_mode("Three", &[Instruction::GainLife(PlayerSet::Controller, 3)]),
        ])],
    }],
    ..CardRules::EMPTY
};
const COPY_ABILITY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YourAbility),
        &[Instruction::CopyTargetAbility { group: 0 }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn random_trigger_mode_is_public_before_responses_and_copies_do_not_reroll() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &ROLL_ON_ENTRY),
        (Card::Shock, &COPY_ABILITY),
    ]);
    let p = Player::P0;
    for (seed, mode) in [(3, 0u16), (0, 1), (1, 2)] {
        let mut g = scenario(p);
        let source = put(&mut g, p, "Grizzly Bears", Zone::Hand);
        let copy = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, source, None);
        act(&mut g, Action::Pass);
        g.state.rng.0 = seed;
        let before = g.snapshot();
        branch(&mut g, Action::Pass);
        let after = g.snapshot();
        let random = g.state.rng;
        assert_ne!(random.0, seed);
        g.restore(&before).unwrap();
        act(&mut g, Action::Pass);
        assert_eq!(g.snapshot(), after);
        assert_eq!(g.state.pending, Pending::Priority);
        assert_eq!(g.state.players[p.index()].life, 20);
        for viewer in [p, p.other()] {
            let view = g.observe(viewer);
            assert_eq!(view.stack.len(), 1);
            assert_eq!(view.stack[0].mode, Some(mode));
        }
        reject(&mut g, Action::ChooseMode { mode });
        let id = g.state.stack[0].id;
        cast(&mut g, copy, Some(Target::Stack(id)));
        passes(&mut g);
        assert_eq!(g.state.stack.len(), 2);
        assert!(g.state.stack[1].is_copy);
        assert_eq!(g.state.stack[1].mode, Some(mode));
        settle(&mut g);
        assert_eq!(
            g.state.players[p.index()].life,
            20 + 2 * (1 + i128::from(mode))
        );
        assert_eq!(g.state.players[p.index()].dilemmas_faced_this_turn, 1);
        assert_eq!(g.state.rng, random);
    }
}

const RANDOM_WITH_TARGET: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ModalRandom(&[
            SpellMode {
                text: "Counter a spell",
                targets: one(TargetRule::Spell),
                program: &[Instruction::Counter],
            },
            random_mode("One", &[Instruction::GainLife(PlayerSet::Controller, 1)]),
        ])],
    }],
    ..CardRules::EMPTY
};

#[test]
fn random_trigger_excludes_modes_that_lack_a_required_target() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RANDOM_WITH_TARGET)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, source, None);
    g.state.rng.0 = 2;
    passes(&mut g);
    assert_eq!(g.observe(p).stack[0].mode, Some(1));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 21);
}

#[test]
fn nontoken_creature_entry_filters_the_observer_itself_and_each_other_entrant() {
    const ENTRY: TriggeredAbility = TriggeredAbility {
        condition: TriggerCondition::PermanentEntersYou {
            kinds: 1,
            nontoken: true,
            subtype: None,
            include_source: true,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCounters {
                subject: Subject::Entering,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    };
    const ARTIFACT: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[ENTRY],
        ..CardRules::EMPTY
    };
    const CREATURE: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[ENTRY],
        ..CardRules::EMPTY
    };
    const MAKE_TOKEN: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5414),
                amount: 1,
                tapped: false,
            }],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Prophetic Prism").unwrap(), &ARTIFACT),
        (Card::GrizzlyBears, &CREATURE),
        (Card::Divination, &MAKE_TOKEN),
    ]);
    let p = Player::P0;
    for (source, is_creature) in [("Prophetic Prism", false), ("Grizzly Bears", true)] {
        let mut g = scenario(p);
        let observer = put(&mut g, p, source, Zone::Hand);
        cast(&mut g, observer, None);
        settle(&mut g);
        let own = u64::from(is_creature);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, own, "{source}");
        assert_eq!(g.counter_count(observer, CounterKind::PlusOne), own);

        let tokens = put(&mut g, p, "Divination", Zone::Hand);
        cast(&mut g, tokens, None);
        settle(&mut g);
        let token = g
            .observe(p)
            .objects
            .into_iter()
            .find(|o| o.zone == Zone::Battlefield && o.is_token())
            .unwrap();
        assert_eq!(g.counter_count(token.id, CounterKind::PlusOne), 0);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, own);

        let other = put(&mut g, p, "Bear Cub", Zone::Hand);
        cast(&mut g, other, None);
        settle(&mut g);
        assert_eq!(g.counter_count(other, CounterKind::PlusOne), 1);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, own + 1);
    }
}
