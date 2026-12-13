use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const RED: Mana = [0, 0, 0, 1, 0, 0];
const LEVEL: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::ClassLevelExactly(1),
    sorcery: true,
    cost: ActivationCost {
        colored: BLUE,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::GainClassLevel(2)],
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
const PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        LEVEL,
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            cost: ActivationCost {
                colored: RED,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::GainClassLevel(3)],
            ..LEVEL
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ConditionalControlledPermanentTapMana {
                kinds: 1,
                condition: StatValue::SourceClassLevelAtLeast(2),
                production: ManaProduction::Tagged {
                    production: &ManaProduction::Choice {
                        mask: 10,
                        amount: 1,
                    },
                    quality: &ManaQuality {
                        restriction: ManaRestriction::InstantSorceryOrClassLevel,
                        spell_bonus: ManaSpellBonus::None,
                        retention: ManaRetention::Step,
                    },
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
const PERMANENT: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 0,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
}));
const SUPPRESS: CardRules = CardRules {
    effect: Effect::Spell(
        PERMANENT,
        &[Instruction::RemoveAbilities {
            subject: Subject::Targets,
            duration: AnimationDuration::EndOfTurn,
        }],
    ),
    ..CardRules::EMPTY
};
const STEAL: CardRules = CardRules {
    effect: Effect::Spell(PERMANENT, &[Instruction::GainControlUntilEndTurn]),
    ..CardRules::EMPTY
};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn tap(grantor: ObjectRef, card: CardId, production: Mana) -> Action {
    Action::TapGrantedMana {
        card,
        grantor,
        production,
    }
}

#[test]
fn the_grant_follows_the_level_and_controller_of_its_provider_and_preserves_mana_restrictions() {
    let identity = Card::from_name("Blacksmith's Talent").unwrap();
    let opt = Card::from_name("Opt").unwrap();
    let _fixture = fixture_rules::activate(&[
        (identity, &PROVIDER),
        (opt, &STEAL),
        (Card::Divination, &SUPPRESS),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, identity, Zone::Battlefield);
    let exact = game.object_ref(source);
    let own = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let sick = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    game.state.objects[sick as usize].summoning_sick = true;
    let foreign = put(&mut game, p.other(), "Goblin Piker", Zone::Battlefield);
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    let enemy_spell = put(&mut game, p.other(), "Shock", Zone::Hand);
    let creature = put(&mut game, p, "Fanatical Firebrand", Zone::Hand);
    let steal = spawn(&mut game, p.other(), opt, Zone::Hand);
    let destroy = put(&mut game, p.other(), "Disenchant", Zone::Hand);
    let blank = spawn(&mut game, p, Card::Divination, Zone::Hand);
    game.state.players[p.index()].mana = [0; 6];
    let red = tap(exact, own, RED);
    let blue = tap(exact, own, BLUE);
    let announce = Action::AnnounceCast { card: spell };
    reject(&mut game, red.clone());
    reject(&mut game, blue.clone());
    reject(&mut game, announce.clone());
    let first_level = put(&mut game, p, "Island", Zone::Battlefield);
    act(&mut game, Action::TapMana { card: first_level });
    act(&mut game, activate(source, 0));
    pay(&mut game);
    reject(&mut game, red.clone());
    settle(&mut game);
    assert_eq!(game.object_view(source).class_level, Some(2));
    assert!(game.legal_actions().contains(&red));
    assert!(game.legal_actions().contains(&blue));
    assert!(game.legal_actions().contains(&announce));
    reject(&mut game, tap(exact, sick, RED));
    reject(&mut game, tap(exact, foreign, RED));
    reject(&mut game, tap(exact, source, RED));
    reject(&mut game, Action::AnnounceCast { card: creature });

    let mut level = game.clone();
    act(&mut level, activate(source, 1));
    act(&mut level, red.clone());
    pay(&mut level);
    settle(&mut level);
    assert_eq!(level.object_view(source).class_level, Some(3));

    // Both sides of the grant participate in the ability layer.
    for blanked in [source, own] {
        let mut disabled = game.clone();
        // Pay with other resources so the tested creature remains untapped.
        disabled.state.players[p.index()].mana = [0, 1, 0, 0, 0, 2];
        cast(&mut disabled, blank, Some(Target::Card(blanked)));
        settle(&mut disabled);
        reject(&mut disabled, red.clone());
        reject(&mut disabled, announce.clone());
    }
    let mut gone = game.clone();
    act(&mut gone, Action::Pass);
    cast(&mut gone, destroy, Some(Target::Card(source)));
    settle(&mut gone);
    reject(&mut gone, red.clone());
    reject(&mut gone, announce.clone());

    let mut stolen = game.clone();
    stolen.state.players[p.other().index()].mana = BLUE;
    act(&mut stolen, Action::Pass);
    cast(&mut stolen, steal, Some(Target::Card(source)));
    settle(&mut stolen);
    assert_eq!(stolen.object_view(source).controller, p.other());
    reject(&mut stolen, red.clone());
    reject(&mut stolen, announce.clone());
    act(&mut stolen, Action::Pass);
    let other_red = tap(exact, foreign, RED);
    assert!(stolen.legal_actions().contains(&other_red));
    reject(&mut stolen, red.clone());
    act(&mut stolen, Action::AnnounceCast { card: enemy_spell });
    act(
        &mut stolen,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    act(&mut stolen, other_red);
    pay(&mut stolen);
    settle(&mut stolen);
    assert_eq!(stolen.state.players[p.index()].life, 18);

    act(&mut game, announce);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    let before = game.snapshot();
    let mut indexed = game.clone();
    let index = game.legal_actions().iter().position(|a| *a == red).unwrap();
    act(&mut game, red.clone());
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    assert!(indexed.legal_actions().contains(&red));
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(own).tapped);
    assert_eq!(game.state.players[p.other().index()].life, 18);
}

const TAPPED_PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        sorcery: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Fixed(BLUE))],
        ..LEVEL
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ConditionalControlledPermanentTapMana {
                kinds: 1,
                condition: StatValue::Not(&StatValue::SourceUntapped),
                production: ManaProduction::Fixed(RED),
            },
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn an_unavailable_grant_can_become_available_in_the_middle_of_a_projected_payment() {
    let artifact = Card::from_name("Short Bow").unwrap();
    let _fixture = fixture_rules::activate(&[(artifact, &TAPPED_PROVIDER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let source = spawn(&mut game, p, artifact, Zone::Battlefield);
    let bearer = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, p, "Lightning Strike", Zone::Hand);
    let red = tap(game.object_ref(source), bearer, RED);
    let blue = Action::ActivateMana {
        card: source,
        ability: 0,
        production: BLUE,
        payment: [0; 6],
        counter_payment: Counters::default(),
    };
    let announce = Action::AnnounceCast { card: spell };
    reject(&mut game, red.clone());

    let mut unavailable = game.clone();
    unavailable.state.objects[bearer as usize].tapped = true;
    assert!(!unavailable.observe(p).actions.contains(&announce));
    reject(&mut unavailable, announce.clone());

    let mut floated = game.clone();
    act(&mut floated, blue.clone());
    assert!(floated.observe(p).actions.contains(&red));
    act(&mut floated, red.clone());
    assert_eq!(
        floated.observe(p).players[p.index()].mana,
        [0, 1, 0, 1, 0, 0]
    );
    cast(&mut floated, spell, Some(Target::Player(p.other())));
    settle(&mut floated);

    // The announcement must find the same two activations in its payment window.
    let checkpoint = game.snapshot();
    let view = game.observe(p);
    let index = view.actions.iter().position(|a| *a == announce).unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(p, view.revision, index).unwrap();
    act(&mut game, announce.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(
        indexed.apply_index(p, view.revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, announce);
    assert_eq!(indexed.snapshot(), game.snapshot());
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    assert!(!game.observe(p).actions.contains(&red));
    act(&mut game, blue);
    assert!(game.object_view(source).tapped);
    assert!(game.observe(p).actions.contains(&red));
    act(&mut game, red);
    pay(&mut game);
    settle(&mut game);
    for played in [&game, &floated] {
        let result = played.observe(p);
        assert_eq!(result.players[p.other().index()].life, 17);
        assert_eq!(result.players[p.index()].mana, [0; 6]);
        assert!(played.object_view(source).tapped && played.object_view(bearer).tapped);
    }
}

#[test]
fn subtype_mana_distinguishes_a_permanents_ability_from_the_same_subtypes_graveyard_ability() {
    const DRAGON_MANA: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            guard: ActivationGuard::Always,
            sorcery: false,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed(RED),
                quality: &ManaQuality {
                    restriction: ManaRestriction::SubtypeSpellOrBattlefieldActivation("Dragon"),
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            })],
            ..LEVEL
        }],
        ..CardRules::EMPTY
    };
    let artifact = Card::from_name("Short Bow").unwrap();
    let _fixture = fixture_rules::activate(&[(artifact, &DRAGON_MANA)]);
    let player = Player::P1;
    let mut root = scenario(player);
    root.state.players[player.index()].mana = [0, 1, 1, 0, 1, 1];
    let provider = spawn(&mut root, player, artifact, Zone::Battlefield);
    let living = put(&mut root, player, "Shivan Dragon", Zone::Battlefield);
    let dead = put(&mut root, player, "Kheru Goldkeeper", Zone::Graveyard);
    let dragon_spell = put(&mut root, player, "Shivan Dragon", Zone::Hand);
    let ordinary = put(&mut root, player, "Shock", Zone::Hand);
    // A fifth mana is within reach, but it cannot pay a Dragon card's renew cost.
    reject(&mut root, activate(dead, 0));
    reject(&mut root, Action::AnnounceCast { card: ordinary });
    act(
        &mut root,
        Action::ActivateMana {
            card: provider,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: RED,
        },
    );
    reject(&mut root, activate(dead, 0));
    reject(&mut root, Action::AnnounceCast { card: ordinary });
    let mut ability = root.clone();
    act(&mut ability, activate(living, 0));
    pay(&mut ability);
    settle(&mut ability);
    assert_eq!(ability.object_view(living).power, 6);
    // With a further unrestricted red the Dragon spell costs exactly six.
    root.state.players[player.index()].mana[3] += 1;
    let mut spell = root.clone();
    cast(&mut spell, dragon_spell, None);
    settle(&mut spell);
    assert_eq!(spell.object_view(dragon_spell).zone, Zone::Battlefield);
    assert_eq!(spell.state.players[player.index()].mana, [0; 6]);
    act(&mut root, activate(dead, 0));
    act(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(living),
        },
    );
    pay(&mut root);
    settle(&mut root);
    assert_eq!(root.object_view(dead).zone, Zone::Exile);
    assert_eq!(root.object_view(living).power, 7);
}
