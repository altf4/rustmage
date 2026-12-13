//! Exact reincarnations, name changes and entry replacement choices during resolution.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const GRAVE_CREATURE: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(GRAVE_CREATURE)),
        &[Instruction::ReturnTargetAndGainToughness],
    ),
    ..CardRules::EMPTY
};
const ENTREE: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::PlusOne, 2)],
        entry_choice: Some(EntryChoiceKind::Color),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn returning_a_creature_gains_its_actual_toughness_after_every_as_entry_choice() {
    let _rules =
        fixture_rules::activate(&[(Card::Divination, &RETURN), (Card::GrizzlyBears, &ENTREE)]);
    let p = Player::P0;
    let mut root = scenario(p);
    let subject = spawn(&mut root, p, Card::GrizzlyBears, Zone::Graveyard);
    let other = spawn(&mut root, p.other(), Card::GrizzlyBears, Zone::Graveyard);
    let spell = spawn(&mut root, p, Card::Divination, Zone::Hand);
    assert_eq!(root.object_view(subject).toughness, 2);
    act(&mut root, Action::AnnounceCast { card: spell });
    reject(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    act(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(subject),
        },
    );
    if root.legal_actions().contains(&Action::FinishTargets) {
        act(&mut root, Action::FinishTargets);
    }
    if root.state.announcing.is_some() {
        pay(&mut root);
    }
    let old_life = root.state.players[p.index()].life;
    let mut stale = root.clone();
    stale.move_object(subject, Zone::Exile);
    stale.move_object(subject, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.state.players[p.index()].life, old_life);
    assert_eq!(stale.object_view(subject).zone, Zone::Graveyard);
    pass_pair(&mut root);
    assert_eq!(root.state.players[p.index()].life, old_life);
    let point = root.snapshot();
    let mut raw = root.clone();
    let mut indexed = root.clone();
    drop(root);
    let color = Action::ChooseEntryValue {
        value: EntryChoiceValue::Color(ChoiceColor::Blue),
    };
    let index = raw
        .legal_actions()
        .iter()
        .position(|a| a == &color)
        .unwrap();
    act(&mut raw, color);
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    settle(&mut raw);
    settle(&mut indexed);
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(raw.object_view(subject).zone, Zone::Battlefield);
    assert_eq!(raw.stats(subject).toughness, 4);
    assert_eq!(raw.state.players[p.index()].life, old_life + 4);
    indexed.restore(&point).unwrap();
    assert_eq!(indexed.snapshot(), point);
}

const ANY_PERMANENT: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 0,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const UNTAP: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &ANY_PERMANENT,
            predicate: &TargetPredicate::WithoutName("Goblin Piker"),
        })),
        program: &[Instruction::Untap],
    }],
    ..CardRules::EMPTY
};
fn activate(game: &mut Game, source: CardId, target: CardId) {
    choose(
        game,
        |a| matches!(a, Action::Activate { card, ability:0, target:Some(Target::Card(id)), .. } if *card==source && *id==target),
    );
}
#[test]
fn name_restrictions_exclude_every_matching_name_even_after_an_in_place_copy() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &UNTAP)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let source = spawn(&mut root, p, Card::GrizzlyBears, Zone::Battlefield);
    let legal = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    let a = spawn(&mut root, p, Card::GoblinPiker, Zone::Battlefield);
    let b = spawn(&mut root, p.other(), Card::GoblinPiker, Zone::Battlefield);
    for forbidden in [a, b] {
        assert!(!root.legal_actions().iter().any(|act|matches!(act,Action::Activate{card,target:Some(Target::Card(id)),..} if *card==source && *id==forbidden)));
    }
    let mut self_target = root.clone();
    activate(&mut self_target, source, source);
    assert!(self_target.object_view(source).tapped);
    settle(&mut self_target);
    assert!(!self_target.object_view(source).tapped);
    root.tap_objects_as(p.other(), &[legal]);
    activate(&mut root, source, legal);
    let mut renamed = root.clone();
    renamed.apply_temporary_copy(
        renamed.object_ref(legal),
        CopyRecipe::new(Card::GoblinPiker),
        CopyDeadline::Permanent,
    );
    settle(&mut renamed);
    assert!(renamed.object_view(legal).tapped);
    settle(&mut root);
    assert!(!root.object_view(legal).tapped);
}

const SPLIT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        &[Instruction::ChooseHalfRoundedUp {
            players: PlayerSet::Controller,
            kind: EffectChoiceKind::ReturnTargetPlayersCreatures,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 1,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }],
    ),
    ..CardRules::EMPTY
};
const PROTECTED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HEXPROOF,
    ..CardRules::EMPTY
};
#[test]
fn caster_selects_half_the_target_players_creatures_together_ignoring_their_hexproof() {
    let _rules =
        fixture_rules::activate(&[(Card::Divination, &SPLIT), (Card::GrizzlyBears, &PROTECTED)]);
    let p = Player::P1;
    for total in 0usize..=4 {
        let mut game = scenario(p);
        let own = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
        let land = put(&mut game, p.other(), "Mountain", Zone::Battlefield);
        let creatures: Vec<_> = (0..total)
            .map(|index| {
                let id = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Battlefield);
                if index == 0 {
                    game.state.objects[id as usize].owner = p;
                }
                id
            })
            .collect();
        let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(p.other())));
        pass_pair(&mut game);
        let to_return = total.div_ceil(2);
        if to_return > 0 {
            let choice = game.observe(p).effect_choice.unwrap();
            assert_eq!(game.actor(), Some(p));
            assert_eq!(choice.required[p.index()], to_return as u32);
            for id in [own, land] {
                let reference = game.object_ref(id);
                reject(&mut game, Action::ChooseEffectObject { object: reference });
            }
            let save = game.snapshot();
            let mut other = game.clone();
            for (index, &id) in creatures[..to_return].iter().enumerate() {
                let action = Action::ChooseEffectObject {
                    object: game.object_ref(id),
                };
                let pos = other
                    .legal_actions()
                    .iter()
                    .position(|a| a == &action)
                    .unwrap();
                act(&mut game, action.clone());
                other.apply_index(p, other.revision(), pos).unwrap();
                if index + 1 < to_return {
                    reject(&mut game, action);
                    assert!(creatures.iter().all(|&id| game.on_battlefield(id)));
                }
            }
            assert_eq!(other.snapshot(), game.snapshot());
            other.restore(&save).unwrap();
            assert!(creatures.iter().all(|&id| other.on_battlefield(id)));
        }
        assert_eq!(game.state.pending, Pending::Priority);
        for (index, &id) in creatures.iter().enumerate() {
            assert_eq!(
                game.object_view(id).zone,
                if index < to_return {
                    Zone::Hand
                } else {
                    Zone::Battlefield
                }
            );
        }
        if total > 0 {
            assert_eq!(game.object_view(creatures[0]).owner, p);
        }
        assert!(game.on_battlefield(own));
    }
}
const EXCHANGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExchangeHandAndLibrary,
            Instruction::ShuffleYourLibrary,
        ],
    ),
    ..CardRules::EMPTY
};
#[test]
fn hand_library_exchange_moves_cards_without_draws_or_discards_even_with_an_empty_zone() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &EXCHANGE)]);
    let p = Player::P0;
    for (in_hand, in_library) in [(3, 2), (0, 4), (3, 0), (0, 0)] {
        let mut root = scenario(p);
        let library = root.state.players[p.index()].library.clone();
        for id in library {
            root.move_object(id, Zone::Graveyard);
        }
        let hand: Vec<_> = (0..in_hand)
            .map(|_| put(&mut root, p, "Goblin Piker", Zone::Hand))
            .collect();
        let library: Vec<_> = (0..in_library)
            .map(|_| put(&mut root, p, "Shivan Dragon", Zone::Library))
            .collect();
        let unused = put(&mut root, p.other(), "Bear Cub", Zone::Hand);
        let spell = spawn(&mut root, p, Card::Divination, Zone::Hand);
        cast(&mut root, spell, None);
        let save = root.snapshot();
        let mut replay = root.clone();
        settle(&mut root);
        assert!(
            hand.iter()
                .all(|&id| root.object_view(id).zone == Zone::Library)
        );
        assert!(
            library
                .iter()
                .all(|&id| root.object_view(id).zone == Zone::Hand)
        );
        assert_eq!(root.object_view(unused).zone, Zone::Hand);
        assert_eq!(root.hand_count(p), in_library);
        assert_eq!(root.state.players[p.index()].library.len(), in_hand);
        assert_eq!(root.state.players[p.index()].cards_drawn_this_turn, 0);
        assert!(root.observe(p.other()).known_hand.is_empty());
        settle(&mut replay);
        assert_eq!(root.snapshot(), replay.snapshot());
        replay.restore(&save).unwrap();
        if let Some(&id) = hand.first() {
            struct Reset;
            impl Drop for Reset {
                fn drop(&mut self) {
                    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|cell| cell.set(None));
                }
            }
            let _reset = Reset;
            zone_replacements::TEST_PREVENT_ZONE_MOVE
                .with(|cell| cell.set(Some(replay.object_ref(id))));
            settle(&mut replay);
            assert!(
                hand.iter()
                    .all(|&i| replay.object_view(i).zone == Zone::Hand)
            );
            assert!(
                library
                    .iter()
                    .all(|&i| replay.object_view(i).zone == Zone::Library)
            );
        }
    }
}

const PERSUASION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[
            Instruction::RollDice(DiceRollSpec::D20),
            Instruction::IfDieResult {
                minimum: 1,
                maximum: 9,
                skip: 1,
            },
            Instruction::ReturnToHand,
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 19,
                skip: 1,
            },
            Instruction::OwnerLibrary,
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 1,
            },
            Instruction::GainControlUntilEndOfNextTurn,
        ],
    ),
    ..CardRules::EMPTY
};
#[test]
fn the_library_choice_belongs_to_the_owner_and_temporary_control_ends_after_the_casters_next_turn()
{
    let _rules = fixture_rules::activate(&[(Card::Divination, &PERSUASION)]);
    let p = Player::P0;
    let mut root = scenario(p);
    let target = spawn(&mut root, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let spell = spawn(&mut root, p, Card::Divination, Zone::Hand);
    cast(&mut root, spell, Some(Target::Card(target)));
    let save = root.snapshot();
    let mut short = root.clone();
    short.state.rng = rustmage_core::rng::Rng(20);
    pass_pair(&mut short);
    assert_eq!(short.object_view(target).zone, Zone::Hand);
    let mut options = root.clone();
    options.state.rng = rustmage_core::rng::Rng(26);
    // The creature is controlled by an opponent, but its owner is the caster.
    options.state.objects[target as usize].owner = p;
    pass_pair(&mut options);
    assert_eq!(options.actor(), Some(p));
    let point = options.snapshot();
    let before = options.object_ref(target);
    act(
        &mut options,
        Action::ChooseLibraryDestination {
            object: before,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_eq!(
        options.state.players[p.index()].library.first(),
        Some(&target)
    );
    options.restore(&point).unwrap();
    act(
        &mut options,
        Action::ChooseLibraryDestination {
            object: before,
            destination: LibraryDestination::Top,
        },
    );
    assert_eq!(options.top_library_card(p), Some(target));
    root.state.rng = rustmage_core::rng::Rng(17);
    pass_pair(&mut root);
    assert_eq!(root.object_view(target).controller, p);
    let mut blinked = root.clone();
    blinked.move_object(target, Zone::Exile);
    blinked.move_object(target, Zone::Battlefield);
    assert_eq!(blinked.object_view(target).controller, p.other());
    root.finish_cleanup();
    assert_eq!(root.object_view(target).controller, p);
    root.finish_cleanup();
    assert_eq!(root.object_view(target).controller, p);
    root.finish_cleanup();
    assert_eq!(root.object_view(target).controller, p.other());
    root.restore(&save).unwrap();
    let rolls = root.state.rng;
    root.move_object(target, Zone::Graveyard);
    settle(&mut root);
    assert_eq!(root.state.rng, rolls);
}

const NO_BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
const ANY_NONLAND: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 0,
    relation: -1,
    other: false,
    nonland: true,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
pub(super) const TREASURE_AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(ANY_NONLAND))),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: -1,
        bonus: NO_BONUS,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedCharacteristics(&AttachedCharacteristics {
                name: None,
                form: PermanentForm::TreasureArtifact,
                creature_types: &[],
                colors: &[],
                base: None,
            }),
            StaticAbilityFragment::RemoveAttachedAbilities,
            StaticAbilityFragment::AttachmentSacrificeMana(ManaProduction::any_color(1)),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn nonland_aura_enters_without_targeting_and_falls_off_an_artifact_that_becomes_a_land() {
    let card = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(card, &TREASURE_AURA)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let forest = put(&mut game, p, "Forest", Zone::Battlefield);
    let artifact_land = put(
        &mut game,
        p.other(),
        "Scene of the Crime",
        Zone::Battlefield,
    );
    let grave_aura = spawn(&mut game, p, card, Zone::Graveyard);
    let restoration = put(&mut game, p, "Brilliant Restoration", Zone::Hand);

    let mut lands_only = game.clone();
    cast(&mut lands_only, restoration, None);
    settle(&mut lands_only);
    assert_eq!(lands_only.object_view(grave_aura).zone, Zone::Graveyard);

    let protected = put(
        &mut game,
        p.other(),
        "Sphinx of the Final Word",
        Zone::Battlefield,
    );
    let boots = put(&mut game, p, "Swiftfoot Boots", Zone::Battlefield);
    let toph = put(&mut game, p, "Toph, the First Metalbender", Zone::Hand);
    let mut casting = game.clone();
    let hand_aura = spawn(&mut casting, p, card, Zone::Hand);
    act(&mut casting, Action::AnnounceCast { card: hand_aura });
    for id in [forest, artifact_land, protected] {
        reject(
            &mut casting,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    assert!(casting.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(boots)
    }));

    cast(&mut game, restoration, None);
    pass_pair(&mut game);
    for id in [forest, artifact_land] {
        let object = game.object_ref(id);
        reject(&mut game, Action::ChooseAuraAttachment { object });
    }
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let attach = Action::ChooseAuraAttachment {
        object: game.object_ref(protected),
    };
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| a == &attach)
        .unwrap();
    act(&mut game, attach);
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    settle(&mut game);
    settle(&mut indexed);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(
        game.object_view(grave_aura).attached_to,
        Some(game.object_ref(protected))
    );

    indexed.restore(&saved).unwrap();
    let object = indexed.object_ref(boots);
    act(&mut indexed, Action::ChooseAuraAttachment { object });
    settle(&mut indexed);
    assert!(indexed.has_subtype(boots, "Treasure"));
    cast(&mut indexed, toph, None);
    settle(&mut indexed);
    assert_eq!(indexed.object_view(boots).kinds, 16 | 2);
    assert_eq!(indexed.object_view(grave_aura).zone, Zone::Graveyard);
    assert!(indexed.has_subtype(boots, "Equipment"));
    assert!(!indexed.has_subtype(boots, "Treasure"));
}

#[test]
fn treasure_aura_keeps_color_and_counters_and_funds_an_actual_spell_by_sacrificing_the_host() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &TREASURE_AURA)]);
    let p = Player::P0;
    let mut root = scenario(p);
    let host = put(&mut root, p, "Shivan Dragon", Zone::Battlefield);
    let equipment = put(&mut root, p, "Basilisk Collar", Zone::Battlefield);
    let attachment = spawn(&mut root, p, aura, Zone::Hand);
    let another = put(&mut root, p.other(), "Grizzly Bears", Zone::Battlefield);
    assert!(root.attach_equipment(root.object_ref(equipment), root.object_ref(host)));
    root.add_counter(host, CounterKind::PlusOne, 2);
    let initial_colors = root.object_view(host).colors;
    cast(&mut root, attachment, Some(Target::Card(host)));
    settle(&mut root);
    let transformed = root.object_view(host);
    assert_eq!(transformed.kinds, 16);
    assert_eq!(transformed.colors, initial_colors);
    assert_eq!(transformed.name, "Shivan Dragon");
    assert!(!transformed.has_subtype("Dragon"));
    assert!(transformed.has_subtype("Treasure"));
    assert_eq!(root.counter_count(host, CounterKind::PlusOne), 2);
    assert!(root.object_view(equipment).attached_to.is_none());
    assert!(!root.keywords(host).contains(Keywords::FLYING));
    let mut removed = root.clone();
    removed.move_object(attachment, Zone::Graveyard);
    assert!(removed.is_creature(host));
    assert!(removed.keywords(host).contains(Keywords::FLYING));
    assert!(!removed.has_subtype(host, "Treasure"));
    root.state.players[p.index()].mana = [0; 6];
    let spell = put(&mut root, p, "Unsummon", Zone::Hand);
    act(&mut root, Action::AnnounceCast { card: spell });
    act(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(another),
        },
    );
    if root.legal_actions().contains(&Action::FinishTargets) {
        act(&mut root, Action::FinishTargets);
    }
    let grantor = root.object_ref(attachment);
    let tap = Action::TapGrantedMana {
        card: host,
        grantor,
        production: [0, 1, 0, 0, 0, 0],
    };
    let checkpoint = root.snapshot();
    let mut index = root.clone();
    let i = index
        .legal_actions()
        .iter()
        .position(|a| a == &tap)
        .unwrap();
    act(&mut root, tap);
    index.apply_index(p, index.revision(), i).unwrap();
    assert_eq!(root.snapshot(), index.snapshot());
    pay(&mut root);
    settle(&mut root);
    assert_eq!(root.object_view(host).zone, Zone::Graveyard);
    assert_eq!(root.object_view(attachment).zone, Zone::Graveyard);
    assert_eq!(root.object_view(another).zone, Zone::Hand);
    index.restore(&checkpoint).unwrap();
    assert!(index.on_battlefield(host));
}
const HAS_RED: StatValue = StatValue::AttachedPermanentHasColor(ChoiceColor::Red);
const RED_AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: NO_BONUS,
    }),
    keywords: Keywords::FLASH,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::RemoveLiveAbilities(
                LiveStaticEffect {
                    recipients: LiveStatRecipients::AttachedOfColor(ChoiceColor::Red),
                    condition: None,
                    power: None,
                    toughness: None,
                    bonus_power: 0,
                    bonus_toughness: 0,
                    keywords: Keywords::NONE,
                    cannot_block_subtype: None,
                },
            )],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttachedUntap(
                UntapRestriction::ControllerStep,
            )],
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: HAS_RED,
                minimum: Some(1),
                maximum: None,
            },
            event: &TriggerCondition::SelfEnters,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::TapAttached],
    }],
    ..CardRules::EMPTY
};

#[test]
fn an_old_aura_trigger_rechecks_its_last_recipients_current_color_after_a_blink() {
    let model = Card::from_name("Charmed Sleep").unwrap();
    let _rules = fixture_rules::activate(&[(model, &RED_AURA)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let red = put(&mut game, p, "Shivan Dragon", Zone::Battlefield);
    let blue = put(&mut game, p, "Faerie Vandal", Zone::Battlefield);
    let aura = spawn(&mut game, p, model, Zone::Hand);
    let blink_aura = put(&mut game, p, "Scrollshift", Zone::Hand);
    let copy = put(&mut game, p, "Fleeting Reflection", Zone::Hand);
    let blink_creature = put(&mut game, p, "Planar Incision", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(red)));
    pass_pair(&mut game);
    let old_aura = game.object_ref(aura);
    let old_red = game.object_ref(red);
    cast(&mut game, blink_aura, Some(Target::Card(aura)));
    pass_pair(&mut game);
    let blue_ref = game.object_ref(blue);
    act(&mut game, Action::ChooseAuraAttachment { object: blue_ref });
    assert_ne!(game.object_ref(aura), old_aura);
    assert_eq!(game.object_view(aura).attached_to, Some(blue_ref));
    assert_eq!(
        game.state.stack.last().unwrap().source.unwrap().object,
        old_aura
    );
    let checkpoint = game.snapshot();
    let mut replay = game.clone();
    settle(&mut game);
    for _ in 0..2 {
        let pass = replay
            .legal_actions()
            .iter()
            .position(|a| *a == Action::Pass)
            .unwrap();
        replay
            .apply_index(replay.actor().unwrap(), replay.revision(), pass)
            .unwrap();
    }
    assert_eq!(game.snapshot(), replay.snapshot());
    assert!(game.object_view(red).tapped);
    assert!(!game.object_view(blue).tapped);

    replay.restore(&checkpoint).unwrap();
    announce(&mut replay, copy, &[Target::Card(red), Target::Card(blue)]);
    settle(&mut replay);
    assert_eq!(replay.object_ref(red), old_red);
    assert_eq!(
        replay.object_view(red).colors,
        replay.object_view(blue).colors
    );
    assert!(!replay.object_view(red).tapped);

    replay.restore(&checkpoint).unwrap();
    cast(&mut replay, blink_creature, Some(Target::Card(red)));
    settle(&mut replay);
    assert_ne!(replay.object_ref(red), old_red);
    assert_eq!(replay.object_view(red).colors, game.object_view(red).colors);
    assert!(!replay.object_view(red).tapped);
    assert!(!replay.object_view(blue).tapped);
}

#[test]
fn directly_phased_aura_checks_its_final_host_and_that_permanents_current_color() {
    let model = Card::from_name("Charmed Sleep").unwrap();
    let _rules = fixture_rules::activate(&[(model, &RED_AURA)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let dragon = put(&mut root, p, "Shivan Dragon", Zone::Battlefield);
    let giant = put(&mut root, p, "Hill Giant", Zone::Battlefield);
    let blue = put(&mut root, p, "Faerie Vandal", Zone::Battlefield);
    let aura = spawn(&mut root, p, model, Zone::Hand);
    let adversary = put(&mut root, p, "Spectral Adversary", Zone::Hand);
    let copy = put(&mut root, p, "Fleeting Reflection", Zone::Hand);
    cast(&mut root, aura, Some(Target::Card(dragon)));
    pass_pair(&mut root);
    let source = root.object_ref(aura);
    let original = root.object_ref(dragon);
    assert_eq!(
        root.state.stack.last().unwrap().source_attachment,
        Some(original)
    );

    for (host, change_color, should_tap) in [
        (dragon, false, true),
        (dragon, true, false),
        (giant, false, true),
        (blue, false, false),
    ] {
        let mut game = root.clone();
        let host_ref = game.object_ref(host);
        if host != dragon {
            // Set up a legal reattachment of the same Aura with its first trigger pending.
            assert!(game.battlefield_aura_can_enchant(aura, host_ref));
            game.commit_equipment_attachment(source, host_ref, true);
        }
        cast(&mut game, adversary, None);
        pass_pair(&mut game);
        pass_pair(&mut game);
        act(&mut game, Action::ChooseX { value: 1 });
        choose(&mut game, |a| matches!(a, Action::PayResolutionMana { .. }));
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(aura),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pass_pair(&mut game);
        assert_eq!(game.object_ref(aura), source);
        assert_eq!(game.object_view(aura).zone, Zone::PhasedOut);
        assert_eq!(game.object_view(aura).attached_to, Some(host_ref));
        assert_eq!(game.object_view(host).zone, Zone::Battlefield);
        assert_eq!(game.state.stack.len(), 1);
        if change_color {
            announce(&mut game, copy, &[Target::Card(host), Target::Card(blue)]);
            pass_pair(&mut game);
            assert_eq!(game.object_view(host).colors, game.object_view(blue).colors);
        }
        let checkpoint = game.snapshot();
        let mut indexed = root.clone();
        indexed.restore(&checkpoint).unwrap();
        for _ in 0..2 {
            let pass = indexed
                .legal_actions()
                .iter()
                .position(|a| *a == Action::Pass)
                .unwrap();
            indexed
                .apply_index(indexed.actor().unwrap(), indexed.revision(), pass)
                .unwrap();
            act(&mut game, Action::Pass);
        }
        assert_eq!(game.snapshot(), indexed.snapshot());
        for id in [dragon, giant, blue] {
            assert_eq!(game.object_view(id).tapped, id == host && should_tap);
        }
    }
}

#[test]
fn attached_color_is_live_for_removing_abilities_and_is_rechecked_for_the_entry_tap() {
    let aura = Card::from_name("Charmed Sleep").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &RED_AURA)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let dragon = put(&mut game, p.other(), "Shivan Dragon", Zone::Battlefield);
    let blue = put(&mut game, p.other(), "Faerie Vandal", Zone::Battlefield);
    let original = game.object_ref(dragon);
    let enchant = spawn(&mut game, p, aura, Zone::Hand);
    cast(&mut game, enchant, Some(Target::Card(dragon)));
    pass_pair(&mut game);
    assert!(!game.keywords(dragon).contains(Keywords::FLYING));
    assert!(game.keywords(blue).contains(Keywords::FLYING));
    assert_eq!(game.state.stack.last().unwrap().source.unwrap().id, enchant);
    let mut changed = game.clone();
    changed.apply_temporary_copy(
        original,
        CopyRecipe::new(game.object_view(blue).card),
        CopyDeadline::Permanent,
    );
    settle(&mut changed);
    assert!(!changed.object_view(dragon).tapped);
    assert!(changed.keywords(dragon).contains(Keywords::FLYING));
    settle(&mut game);
    assert!(game.object_view(dragon).tapped);
    game.grant_keyword_effects_for_incarnation(&[dragon], game.object_ref(blue), Keywords::FLYING);
    assert!(game.keywords(dragon).contains(Keywords::FLYING));
    game.untap_objects(&[dragon], untap_rules::UntapCause::Effect);
    assert!(!game.object_view(dragon).tapped);
    let second = spawn(&mut changed, p, aura, Zone::Hand);
    cast(&mut changed, second, Some(Target::Card(blue)));
    pass_pair(&mut changed);
    assert!(changed.state.stack.is_empty());
    assert!(!changed.object_view(blue).tapped);
}

const OPTIONAL_ENTRY_COUNTER: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    extras: &CardExtras {
        entry_reveal_counter: Some(("Dragon", CounterKind::PlusOne)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
#[test]
fn revealing_is_optional_even_with_a_dragon_and_applies_counters_during_replaced_or_noncast_entry()
{
    let _rules = fixture_rules::activate(&[
        (Card::GoblinPiker, &OPTIONAL_ENTRY_COUNTER),
        (Card::Divination, &RETURN),
    ]);
    let p = Player::P0;
    for (board, hand, reveal, cast_normally, double) in [
        (false, false, false, true, false),
        (false, true, false, true, false),
        (false, true, true, true, true),
        (true, false, false, false, false),
        (true, true, false, true, false),
        (true, true, true, false, false),
    ] {
        let mut root = scenario(p);
        if board {
            put(&mut root, p, "Shivan Dragon", Zone::Battlefield);
        }
        if double {
            put(&mut root, p, "Doubling Season", Zone::Battlefield);
        }
        let hand_dragon = hand.then(|| put(&mut root, p, "Shivan Dragon", Zone::Hand));
        let outsider = put(&mut root, p.other(), "Shivan Dragon", Zone::Hand);
        let subject = spawn(
            &mut root,
            p,
            Card::GoblinPiker,
            if cast_normally {
                Zone::Hand
            } else {
                Zone::Graveyard
            },
        );
        if cast_normally {
            cast(&mut root, subject, None);
        } else {
            let spell = spawn(&mut root, p, Card::Divination, Zone::Hand);
            cast(&mut root, spell, Some(Target::Card(subject)));
        }
        pass_pair(&mut root);
        assert_eq!(
            root.state.pending,
            Pending::EntryBehold { player: p },
            "board={board}, hand={hand}, reveal={reveal}, cast_normally={cast_normally}, double={double}"
        );
        assert!(!root.on_battlefield(subject));
        let illegal = Action::ChooseEntryBehold {
            object: Some(root.object_ref(outsider)),
        };
        reject(&mut root, illegal);
        if let Some(card) = hand_dragon {
            assert!(
                !root
                    .observe(p.other())
                    .known_hand
                    .contains(&root.object_ref(card))
            );
        }
        let action = Action::ChooseEntryBehold {
            object: hand_dragon.filter(|_| reveal).map(|id| root.object_ref(id)),
        };
        let save = root.snapshot();
        let mut raw = root.clone();
        let mut indexed = root.clone();
        drop(root);
        let at = indexed
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        act(&mut raw, action);
        indexed.apply_index(p, indexed.revision(), at).unwrap();
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert!(raw.on_battlefield(subject));
        assert!(!raw.object_view(subject).tapped);
        let count = if board || reveal {
            if double { 2 } else { 1 }
        } else {
            0
        };
        assert_eq!(raw.counter_count(subject, CounterKind::PlusOne), count);
        if let Some(card) = hand_dragon {
            assert_eq!(
                raw.observe(p.other())
                    .known_hand
                    .contains(&raw.object_ref(card)),
                reveal
            );
        }
        indexed.restore(&save).unwrap();
        assert_eq!(indexed.state.pending, Pending::EntryBehold { player: p });
    }
}
