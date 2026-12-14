//! Protection distinguishes a source's creature card type from its creature subtypes.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, object, one};
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::{cards::*, engine::*};

const PROTECTED: CardRules = CardRules {
    effect: Effect::Creature(2, 8),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ProtectionFromCreatureSubtype("God")],
    }],
    ..CardRules::EMPTY
};
const UNQUALIFIED: CardRules = CardRules {
    effect: Effect::Creature(2, 8),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ProtectionFromSubtype("God")],
    }],
    ..CardRules::EMPTY
};
const fn ability(targets: TargetPlan, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost::ZERO,
        targets,
        program,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }
}
const PING: &[ActivatedAbility] = &[
    ability(one(TargetRule::Creature), &[Instruction::Damage(2)]),
    ability(
        TargetPlan::NONE,
        &[Instruction::DamageCreaturesExceptControlledTokens(2)],
    ),
];
const GOD: CardRules = CardRules {
    effect: Effect::Creature(2, 8),
    activated: PING,
    ..CardRules::EMPTY
};
const KINDRED: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::CHANGELING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::Changeling],
    }],
    activated: PING,
    ..CardRules::EMPTY
};
const ANIMATE: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(16)),
        &[Instruction::AnimateTargets(AnimationSpec {
            artifact: true,
            creature_types: AnimationCreatureTypes::Additional(&["Construct"]),
            base: Some((4, 6)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        })],
    ),
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn start(g: &mut Game, source: CardId, ability: u16) {
    act(
        g,
        Action::AnnounceActivate {
            card: source,
            ability,
            counter_payment: Counters::default(),
        },
    );
}
fn select(g: &mut Game, target: CardId) {
    act(
        g,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}
fn finish_payment(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
fn target(g: &mut Game, source: CardId, ability: u16, target: CardId) {
    start(g, source, ability);
    select(g, target);
    finish_payment(g);
}
fn cannot_target(g: &mut Game, id: CardId) {
    reject(
        g,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
}
fn equip(g: &mut Game, equipment: CardId, ability: u16, recipient: CardId) {
    target(g, equipment, ability, recipient);
    settle(g);
    assert_eq!(
        g.object_view(equipment).attached_to,
        Some(g.object_ref(recipient))
    );
}

#[test]
fn kindred_god_spells_and_noncreature_sources_can_target_and_damage_the_protected_creature() {
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PROTECTED),
        (Card::HillGiant, &UNQUALIFIED),
        (card("Hazoret, Godseeker"), &GOD),
        (card("Firdoch Core"), &KINDRED),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    let protected = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let any_god = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let god = put(&mut g, p, "Hazoret, Godseeker", Zone::Battlefield);
    let core = put(&mut g, p, "Firdoch Core", Zone::Battlefield);
    let ordinary = put(&mut g, p, "Serra Angel", Zone::Battlefield);
    assert!(g.object_view(core).has_subtype("God"));
    assert!(!g.object_view(core).is_creature());
    let origin = g.snapshot();
    start(&mut g, god, 0);
    cannot_target(&mut g, protected);
    cannot_target(&mut g, any_god);
    select(&mut g, ordinary);
    finish_payment(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(ordinary).damage, 2);

    g.restore(&origin).unwrap();
    start(&mut g, core, 0);
    cannot_target(&mut g, any_god);
    let action = Action::ChooseTarget {
        target: Target::Card(protected),
    };
    let mut branch = g.clone();
    let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
    branch.apply_index(p, branch.revision(), index).unwrap();
    act(&mut g, action);
    assert_eq!(branch.snapshot(), g.snapshot());
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    finish_payment(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(protected).damage, 2);

    g.restore(&origin).unwrap();
    let spell = put(&mut g, p, "Nameless Inversion", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    cannot_target(&mut g, any_god);
    select(&mut g, protected);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, protected), (5, 5));
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn source_creature_type_is_rechecked_on_resolution_and_at_its_last_battlefield_incarnation() {
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PROTECTED),
        (card("Firdoch Core"), &KINDRED),
        (card("Opt"), &ANIMATE),
    ]);
    let p = Player::P0;
    for index in [0, 1] {
        let mut g = scenario(p);
        let shielded = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        let collateral = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
        let core = put(&mut g, p, "Firdoch Core", Zone::Battlefield);
        start(&mut g, core, index);
        if index == 0 {
            select(&mut g, shielded);
        }
        finish_payment(&mut g);
        let origin = g.snapshot();
        for (animated, gone) in [(false, false), (false, true), (true, false), (true, true)] {
            g.restore(&origin).unwrap();
            if animated {
                let spell = put(&mut g, p, "Opt", Zone::Hand);
                cast(&mut g, spell, Some(Target::Card(core)));
                passes(&mut g);
                assert!(g.object_view(core).is_creature() && g.has_subtype(core, "God"));
            }
            if gone {
                let removal = put(&mut g, p, "Disenchant", Zone::Hand);
                cast(&mut g, removal, Some(Target::Card(core)));
                passes(&mut g);
                assert_eq!(g.object_view(core).zone, Zone::Graveyard);
                assert!(!g.object_view(core).is_creature());
                assert!(g.object_view(core).has_subtype("God"));
            }
            settle(&mut g);
            assert_eq!(g.object_view(shielded).damage, if animated { 0 } else { 2 });
            assert_eq!(
                g.object_view(collateral).damage,
                if index == 1 { 2 } else { 0 }
            );
        }
    }
}

#[test]
fn blockers_and_reconfiguring_equipment_use_their_current_creature_type() {
    const ATTACHMENTS: CardRules = CardRules {
        effect: Effect::Creature(2, 8),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::ProtectionFromCreatureSubtype("Equipment"),
                StaticAbilityFragment::ProtectionFromCreatureSubtype("Aura"),
            ],
        }],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PROTECTED),
        (Card::HillGiant, &ATTACHMENTS),
        (card("Hazoret, Godseeker"), &GOD),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let god = put(&mut g, p.other(), "Hazoret, Godseeker", Zone::Battlefield);
    let shapeshifter = put(&mut g, p.other(), "Three Tree Mascot", Zone::Battlefield);
    let origin = g.snapshot();
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    for illegal in [god, shapeshifter] {
        reject(
            &mut g,
            Action::Block {
                blocker: illegal,
                attacker,
            },
        );
    }
    act(&mut g, Action::Block { blocker, attacker });
    act(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.blocks, vec![(blocker, attacker)]);

    g.restore(&origin).unwrap();
    let bearer = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let gear = put(&mut g, p, "Cloudsteel Kirin", Zone::Battlefield);
    let can_attach = |game: &Game, expected| {
        let goal = FundingGoal {
            actor: p,
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        };
        let world = FundingState::from_game(game, &goal);
        let source = game.object_ref(gear);
        let target = game.object_ref(bearer);
        assert_eq!(game.equipment_can_attach(source, target), expected);
        assert_eq!(equipment::can_attach(&world, source, target), expected);
    };
    assert!(g.object_view(gear).is_creature());
    can_attach(&g, false);
    start(&mut g, gear, 0);
    cannot_target(&mut g, bearer);
    select(&mut g, attacker);
    finish_payment(&mut g);
    settle(&mut g);
    assert!(!g.object_view(gear).is_creature() && g.has_subtype(gear, "Equipment"));
    can_attach(&g, true);
    equip(&mut g, gear, 0, bearer);
    let aura = put(&mut g, p, "Pacifism", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(bearer)));
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(bearer)));
    assert!(g.battlefield_aura_can_enchant(aura, g.object_ref(bearer)));
}

#[test]
fn eater_of_virtue_grants_the_exiled_bearers_qualified_protection_to_its_current_bearer() {
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PROTECTED),
        (card("Hazoret, Godseeker"), &GOD),
        (card("Firdoch Core"), &KINDRED),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let donor = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let second = put(&mut g, p, "Serra Angel", Zone::Battlefield);
    let gear = put(&mut g, p, "Eater of Virtue", Zone::Battlefield);
    let god = put(&mut g, p, "Hazoret, Godseeker", Zone::Battlefield);
    let core = put(&mut g, p, "Firdoch Core", Zone::Battlefield);
    equip(&mut g, gear, 0, donor);
    let murder = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(donor)));
    settle(&mut g);
    assert_eq!(g.object_view(donor).zone, Zone::Exile);
    equip(&mut g, gear, 0, first);
    let check = |g: &Game, recipient| {
        g.object_view(recipient).static_grant_available(
            g.object_ref(gear),
            card("Eater of Virtue"),
            GrantedStaticRule::ProtectionFromCreatureSubtype("God"),
        )
    };
    assert!(check(&g, first));
    assert!(!check(&g, second));
    let origin = g.snapshot();
    start(&mut g, god, 0);
    cannot_target(&mut g, first);
    select(&mut g, second);
    finish_payment(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(second).damage, 2);

    g.restore(&origin).unwrap();
    target(&mut g, core, 0, first);
    settle(&mut g);
    assert_eq!(g.object_view(first).damage, 2);
    equip(&mut g, gear, 0, second);
    assert!(!check(&g, first));
    assert!(check(&g, second));
    start(&mut g, god, 0);
    cannot_target(&mut g, second);
    select(&mut g, first);
    finish_payment(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);

    g.restore(&origin).unwrap();
    let dis = put(&mut g, p, "Disenchant", Zone::Hand);
    cast(&mut g, dis, Some(Target::Card(gear)));
    settle(&mut g);
    assert!(!check(&g, first));
    target(&mut g, god, 0, first);
    settle(&mut g);
    assert_eq!(g.object_view(first).damage, 2);
    assert_eq!(g.object_view(donor).zone, Zone::Exile);
}

#[test]
fn a_source_that_gains_god_after_payment_uses_its_predeparture_type_even_when_it_phases_out() {
    const GRANT: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Creature),
            &[
                Instruction::ChangeCreatureTypesUntilEndTurn {
                    subject: Subject::Targets,
                    types: &["God"],
                    additional: true,
                },
                Instruction::Grow {
                    subject: Subject::Targets,
                    power: 3,
                    toughness: 3,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PROTECTED),
        (Card::GoblinPiker, &GOD),
        (Card::GiantGrowth, &GRANT),
    ]);
    let p = Player::P0;
    for ability in [0, 1] {
        let mut game = scenario(p);
        let shielded = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
        let collateral = put(&mut game, p.other(), "Serra Angel", Zone::Battlefield);
        let goblin = put(&mut game, p, "Goblin Piker", Zone::Battlefield);
        let exact = game.object_ref(goblin);
        assert!(!game.object_view(goblin).has_subtype("God"));
        start(&mut game, goblin, ability);
        if ability == 0 {
            select(&mut game, shielded);
        }
        finish_payment(&mut game);
        let checkpoint = game.snapshot();
        for add_god in [false, true] {
            for phase in [false, true] {
                game.restore(&checkpoint).unwrap();
                if add_god {
                    let spell = put(&mut game, p, "Giant Growth", Zone::Hand);
                    cast(&mut game, spell, Some(Target::Card(goblin)));
                    passes(&mut game);
                    assert!(game.object_view(goblin).has_subtype("God"));
                    assert_eq!(game.stats(goblin).power, 5);
                }
                if phase {
                    let march = put(&mut game, p, "March of Swirling Mist", Zone::Hand);
                    act(&mut game, Action::AnnounceCast { card: march });
                    act(&mut game, Action::ChooseX { value: 1 });
                    if game.x_choice().is_some() {
                        act(&mut game, Action::ChooseX { value: 0 });
                    }
                    select(&mut game, goblin);
                    pay(&mut game);
                    passes(&mut game);
                    assert_eq!(game.object_ref(goblin), exact);
                    assert_eq!(game.object_view(goblin).zone, Zone::PhasedOut);
                    assert_eq!(
                        game.state.stack.last().unwrap().source.unwrap().facts.power,
                        2
                    );
                } else {
                    let removal = put(&mut game, p, "Murder", Zone::Hand);
                    cast(&mut game, removal, Some(Target::Card(goblin)));
                    passes(&mut game);
                    assert_ne!(game.object_ref(goblin), exact);
                    assert_eq!(game.object_view(goblin).zone, Zone::Graveyard);
                }
                if ability == 0 {
                    assert_eq!(
                        game.item_target_matches(
                            game.state.stack.last().unwrap(),
                            TargetRule::Creature,
                            Target::Card(shielded)
                        ),
                        !add_god
                    );
                }
                let mut replay = game.clone();
                settle(&mut replay);
                settle(&mut game);
                assert_eq!(game.snapshot(), replay.snapshot());
                assert_eq!(
                    game.object_view(shielded).damage,
                    if add_god { 0 } else { 2 }
                );
                assert_eq!(
                    game.object_view(collateral).damage,
                    if ability == 1 { 2 } else { 0 }
                );
            }
        }
    }
}
