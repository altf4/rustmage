//! Subtype protection across actual damage, spell/ability targets, attachments and blocking.
use crate::support::*;
use rustmage::Card;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::engine::*;

const CREATURE: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE));
const fn ability(
    cost: ActivationCost,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost,
        targets,
        program,
        sorcery: false,
        once_per_turn: false,
    }
}
const PROTECTED: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ProtectionFromSubtype("Coyote")],
    }],
    activated: &[ability(
        ActivationCost {
            generic: 3,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        TargetPlan::NONE,
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::ONLY_HASTE_BLOCKERS,
        }],
    )],
    ..CardRules::EMPTY
};
const PROTECTED_ATTACHMENTS: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ProtectionFromSubtype("Aura"),
            StaticAbilityFragment::ProtectionFromSubtype("Equipment"),
        ],
    }],
    ..CardRules::EMPTY
};
const COYOTE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HASTE,
    ..CardRules::EMPTY
};
const DAMAGE_SOURCE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ability(ActivationCost::ZERO, CREATURE, &[Instruction::damage(2)]),
        ability(
            ActivationCost::ZERO,
            TargetPlan::NONE,
            &[Instruction::DamageCreaturesExceptControlledTokens(2)],
        ),
    ],
    ..CardRules::EMPTY
};
const BLANK: CardRules = CardRules {
    effect: Effect::Spell(
        CREATURE,
        &[Instruction::RemoveTargetAbilitiesUntilEndOfTurn],
    ),
    ..CardRules::EMPTY
};

fn activate(g: &mut Game, source: CardId, index: u16) {
    act(
        g,
        Action::AnnounceActivate {
            card: source,
            ability: index,
            counter_payment: Counters::default(),
        },
    );
}

fn setup_blocks(g: &mut Game, attacker: CardId) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(g, Action::Attack { card: attacker });
    act(g, Action::FinishAttackers);
    act(g, Action::Pass);
    act(g, Action::Pass);
    assert_eq!(g.state.pending, Pending::Blockers);
}

#[test]
fn subtype_protection_and_haste_only_evasion_each_qualify_blockers_at_declaration() {
    let coyote = Card::from_name("Cunning Coyote").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROTECTED), (coyote, &COYOTE)]);
    let player = Player::P0;
    let mut g = scenario(player);
    let source = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
    let wolf = spawn(&mut g, player.other(), coyote, Zone::Battlefield);
    let regular = put(&mut g, player.other(), "Bear Cub", Zone::Battlefield);
    let haste = put(&mut g, player.other(), "Goblin Piker", Zone::Battlefield);
    let changeling = put(
        &mut g,
        player.other(),
        "Changeling Wayfinder",
        Zone::Battlefield,
    );
    g.grant_keyword_effects(&[haste, changeling], g.object_ref(source), Keywords::HASTE);
    assert!(g.has_subtype(changeling, "Coyote"));
    let forests: Vec<_> = (0..3)
        .map(|_| put(&mut g, player, "Forest", Zone::Battlefield))
        .collect();
    let block = |blocker| Action::Block {
        blocker,
        attacker: source,
    };

    let mut early = g.clone();
    activate(&mut early, source, 0);
    pay(&mut early);
    settle(&mut early);
    setup_blocks(&mut early, source);
    for creature in [wolf, changeling, regular] {
        reject(&mut early, block(creature));
    }
    act(&mut early, block(haste));
    act(&mut early, Action::FinishBlockers);
    assert_eq!(early.state.blocks, vec![(haste, source)]);

    setup_blocks(&mut g, source);
    reject(&mut g, block(wolf));
    reject(&mut g, block(changeling));
    act(&mut g, block(regular));
    act(&mut g, Action::FinishBlockers);
    for card in forests {
        act(&mut g, Action::TapMana { card });
    }
    activate(&mut g, source, 0);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.blocks, vec![(regular, source)]);
    assert!(g.state.attackers[0].blocked);
}

#[test]
fn target_preflight_and_resolution_use_effective_and_departed_source_subtypes() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PROTECTED),
        (Card::GoblinPiker, &DAMAGE_SOURCE),
        (Card::GiantGrowth, &BLANK),
    ]);
    let player = Player::P0;
    let coyote = Card::from_name("Cunning Coyote").unwrap();
    for index in [0, 1] {
        for departs in [false, true] {
            let mut g = scenario(player);
            let protected = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
            let source = put(&mut g, player, "Goblin Piker", Zone::Battlefield);
            let collateral = put(&mut g, player.other(), "Hill Giant", Zone::Battlefield);
            activate(&mut g, source, index);
            if index == 0 {
                act(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Card(protected),
                    },
                );
            }
            if matches!(g.state.pending, Pending::PayCosts { .. }) {
                pay(&mut g);
            }
            let exact = g.object_ref(source);
            g.apply_temporary_copy(exact, CopyRecipe::new(coyote), CopyDeadline::EndOfTurn);
            assert!(g.has_subtype(source, "Coyote"));
            if departs {
                g.move_object(source, Zone::Hand);
                g.move_object(source, Zone::Battlefield);
                assert_ne!(exact, g.object_ref(source));
                assert!(!g.has_subtype(source, "Coyote"));
            }
            let checkpoint = g.snapshot();
            let mut raw = g.clone();
            settle(&mut raw);
            g.restore(&checkpoint).unwrap();
            settle(&mut g);
            assert_eq!(raw.snapshot(), g.snapshot());
            assert_eq!(g.state.objects[protected as usize].damage, 0);
            assert_eq!(
                g.state.objects[collateral as usize].damage,
                if index == 1 { 2 } else { 0 }
            );
        }
    }

    let mut g = scenario(player);
    let protected = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
    let kindred = put(&mut g, player, "Crib Swap", Zone::Hand);
    assert!(Card::from_name("Crib Swap").unwrap().has_subtype("Coyote"));
    reject(&mut g, Action::AnnounceCast { card: kindred });
    let blank = put(&mut g, player, "Giant Growth", Zone::Hand);
    cast(&mut g, blank, Some(Target::Card(protected)));
    settle(&mut g);
    cast(&mut g, kindred, Some(Target::Card(protected)));
    settle(&mut g);
    assert_eq!(g.state.objects[protected as usize].zone, Zone::Exile);
}

#[test]
fn subtype_protection_refuses_attachment_in_each_world_and_cleans_existing_attachments() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROTECTED_ATTACHMENTS)]);
    let player = Player::P0;
    let mut g = scenario(player);
    let bearer = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
    let bearer = g.object_ref(bearer);
    let aura = put(&mut g, player, "Cooped Up", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(bearer.card)));
    settle(&mut g);
    let equipment = put(&mut g, player, "Swiftfoot Boots", Zone::Battlefield);
    let equipment = g.object_ref(equipment);
    assert!(g.attach_equipment(equipment, bearer));
    assert_eq!(g.state.objects[aura as usize].attached_to, Some(bearer));

    g.apply_temporary_copy(
        bearer,
        CopyRecipe::new(Card::HillGiant),
        CopyDeadline::EndOfTurn,
    );
    g.state_based_actions();
    assert_eq!(g.state.objects[aura as usize].zone, Zone::Graveyard);
    assert_eq!(g.state.objects[equipment.card as usize].attached_to, None);
    assert_eq!(
        g.state.objects[equipment.card as usize].zone,
        Zone::Battlefield
    );
    assert!(!g.equipment_can_attach(equipment, bearer));

    let movement = g.entry_move(aura, Zone::Battlefield, false);
    let goal = FundingGoal {
        actor: player,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let world = FundingState::from_game(&g, &goal);
    assert!(
        world.after_entries(vec![movement.clone()], &[], &mut |next| {
            assert_eq!(next.object(aura).zone, Zone::Graveyard);
            true
        })
    );
    g.stage_entries(vec![movement], None);
    assert!(!g.advance_entries());
    assert_eq!(g.state.objects[aura as usize].zone, Zone::Graveyard);
}

#[test]
fn protection_prevents_actual_damage_only_when_prevention_is_allowed() {
    let coyote = Card::from_name("Cunning Coyote").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROTECTED), (coyote, &COYOTE)]);
    let player = Player::P0;
    let mut g = scenario(player);
    let target = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
    let source = spawn(&mut g, player.other(), coyote, Zone::Battlefield);
    let event = DamageEvent {
        source: g.damage_source(source),
        target: Target::Card(target),
        amount: 2,
        preventable: true,
        combat: false,
    };
    g.apply_damage_batch(&[event]);
    assert_eq!(g.state.objects[target as usize].damage, 0);
    g.apply_damage_batch(&[DamageEvent {
        preventable: false,
        ..event
    }]);
    assert_eq!(g.state.objects[target as usize].damage, 2);
}

#[test]
fn protection_from_artifacts_and_enchantments_refuses_and_detaches_each_type() {
    const BOTH: CardRules = CardRules {
        effect: Effect::Creature(3, 4),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::ProtectionFrom(ProtectionQuality::Artifacts),
                StaticAbilityFragment::ProtectionFrom(ProtectionQuality::Enchantments),
            ],
        }],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &BOTH)]);
    let player = Player::P0;
    let mut g = scenario(player);
    let id = put(&mut g, player, "Bear Cub", Zone::Battlefield);
    let recipient = g.object_ref(id);
    let aura = put(&mut g, player, "Cooped Up", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(id)));
    settle(&mut g);
    let boots = put(&mut g, player, "Swiftfoot Boots", Zone::Battlefield);
    let equipment = g.object_ref(boots);
    assert!(g.attach_equipment(equipment, recipient));
    g.apply_temporary_copy(
        recipient,
        CopyRecipe::new(Card::HillGiant),
        CopyDeadline::EndOfTurn,
    );
    g.state_based_actions();
    assert!(g.state.objects[boots as usize].attached_to.is_none());
    assert!(!g.equipment_can_attach(equipment, recipient));
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    g.move_object(aura, Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: aura });
    let attacker = put(&mut g, player.other(), "Gingerbrute", Zone::Battlefield);
    let damage = DamageEvent {
        source: g.damage_source(attacker),
        target: Target::Card(id),
        amount: 1,
        preventable: true,
        combat: false,
    };
    g.apply_damage_batch(&[damage]);
    assert_eq!(g.object_view(id).damage, 0);
    g.apply_damage_batch(&[DamageEvent {
        preventable: false,
        ..damage
    }]);
    assert_eq!(g.object_view(id).damage, 1);
}

#[test]
fn protection_from_monocolored_uses_the_sources_effective_color_count_and_lki() {
    const MONO: CardRules = CardRules {
        effect: Effect::Creature(3, 4),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ProtectionFrom(
                ProtectionQuality::Monocolored,
            )],
        }],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (Card::HillGiant, &MONO),
        (Card::GoblinPiker, &DAMAGE_SOURCE),
    ]);
    for (colors, amount) in [(0, 2), (1, 0), (3, 2)] {
        let p = Player::P0;
        let mut g = scenario(p);
        let target = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let source = put(&mut g, p, "Goblin Piker", Zone::Battlefield);
        g.set_color_effects(&[source], 3, AnimationDuration::Permanent);
        activate(&mut g, source, 0);
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        g.set_color_effects(&[source], colors, AnimationDuration::Permanent);
        g.move_object(source, Zone::Hand);
        settle(&mut g);
        assert_eq!(g.object_view(target).damage, amount);
    }
}

#[test]
fn temporary_creature_protection_distinguishes_humans_and_opposing_controllers() {
    const OPPOSING: CardRules = CardRules {
        effect: Effect::Spell(
            CREATURE,
            &[Instruction::GrantTargetSelfAbilityUntilEndOfTurn(
                SelfGrantedAbilityKind::ProtectionFrom(ProtectionQuality::OpposingCreatures),
            )],
        ),
        ..CardRules::EMPTY
    };
    const NON_HUMAN: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::GrantControlledCreatureSelfAbilityUntilEndOfTurn(
                    SelfGrantedAbilityKind::ProtectionFrom(ProtectionQuality::NonHumanCreatures),
                ),
            ],
        ),
        ..CardRules::EMPTY
    };
    let p = Player::P0;
    for opposing in [false, true] {
        let _scope = fixture_rules::activate(&[(
            Card::GiantGrowth,
            if opposing { &OPPOSING } else { &NON_HUMAN },
        )]);
        let mut g = scenario(p);
        let target = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let foe = put(&mut g, p.other(), "Goblin Piker", Zone::Battlefield);
        let human = put(&mut g, p.other(), "Youthful Knight", Zone::Battlefield);
        g.set_color_effects(&[foe], 0, AnimationDuration::Permanent);
        let spell = put(&mut g, p, "Giant Growth", Zone::Hand);
        cast(&mut g, spell, opposing.then_some(Target::Card(target)));
        settle(&mut g);
        for (source, amount) in [
            (own, i128::from(opposing)),
            (foe, 0),
            (human, i128::from(!opposing)),
        ] {
            let mut branch = g.clone();
            let event = DamageEvent {
                source: branch.damage_source(source),
                target: Target::Card(target),
                amount: 1,
                preventable: true,
                combat: false,
            };
            branch.apply_damage_batch(&[event]);
            assert_eq!(branch.object_view(target).damage, amount);
        }
        let mut late = g.clone();
        let new = put(&mut late, p, "Bear Cub", Zone::Battlefield);
        let event = DamageEvent {
            source: late.damage_source(foe),
            target: Target::Card(new),
            amount: 1,
            preventable: true,
            combat: false,
        };
        late.apply_damage_batch(&[event]);
        assert_eq!(late.object_view(new).damage, 1);
        setup_blocks(&mut g, target);
        reject(
            &mut g,
            Action::Block {
                attacker: target,
                blocker: foe,
            },
        );
        let block = Action::Block {
            attacker: target,
            blocker: human,
        };
        if opposing {
            reject(&mut g, block);
        } else {
            act(&mut g, block);
        }
    }
}

#[test]
fn protection_color_is_chosen_during_resolution_and_ends_at_cleanup() {
    const COLOR: CardRules = CardRules {
        effect: Effect::Spell(CREATURE, &[Instruction::PROTECTION_FROM_COLOR]),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::GiantGrowth, &COLOR)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let target = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let card = put(&mut g, p, "Giant Growth", Zone::Hand);
    cast(&mut g, card, Some(Target::Card(target)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let view = g.observe(p).keyword_choice.unwrap();
    assert_eq!(view.recipients, [g.object_ref(target)]);
    assert_eq!(
        view.choices,
        [
            Keywords::PROTECTION_WHITE,
            Keywords::PROTECTION_BLUE,
            Keywords::PROTECTION_BLACK,
            Keywords::PROTECTION_RED,
            Keywords::PROTECTION_GREEN,
        ]
    );
    reject(&mut g, Action::ChooseKeyword { index: 5 });
    let before = g.snapshot();
    let mut indexed = g.clone();
    let choice = Action::ChooseKeyword { index: 3 };
    let index = g
        .legal_actions()
        .iter()
        .position(|action| action == &choice)
        .unwrap();
    act(&mut g, choice);
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    act(&mut indexed, Action::ChooseKeyword { index: 0 });
    assert!(
        indexed
            .keywords(target)
            .contains(Keywords::PROTECTION_WHITE)
    );
    assert!(g.keywords(target).contains(Keywords::PROTECTION_RED));
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: shock });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    pay(&mut g);
    settle(&mut g);
    g.state.step = Step::End;
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert!(!g.keywords(target).contains(Keywords::PROTECTION_RED));
}
