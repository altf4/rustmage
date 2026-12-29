use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

#[test]
fn a_modal_back_land_in_hand_uses_the_land_play_and_ignores_spell_casting_bans() {
    let rules = fixture_rules::activate(&[]);
    let island = Card::from_name("Island").unwrap();
    rules.pair_faces(Card::Forest, island);
    let p = Player::P0;
    let mut root = scenario(p);
    let card = put(&mut root, p, "Forest", Zone::Hand);
    let second = put(&mut root, p, "Plains", Zone::Hand);
    let action = Action::PlayLandBack { card };
    reject(&mut root, Action::AnnounceBack { card });
    let mut spent_land_play = root.clone();
    act(&mut spent_land_play, Action::PlayLand { card: second });
    reject(&mut spent_land_play, action.clone());
    reject(&mut spent_land_play, Action::AnnounceBack { card });
    let mut other_turn = root.clone();
    other_turn.state.active = p.other();
    reject(&mut other_turn, action.clone());

    for spell_ban in [false, true] {
        let mut game = root.clone();
        game.state.casting_prohibited = spell_ban;
        let saved = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        act(&mut game, action.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&saved).unwrap();
        act(&mut indexed, action.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        let played = game.object_view(card);
        assert_eq!((played.card, played.zone), (island, Zone::Battlefield));
        reject(&mut game, Action::PlayLand { card: second });
    }
}

#[test]
fn a_free_cast_permission_offers_the_spell_front_and_keeps_the_back_a_land_play() {
    let rules = fixture_rules::activate(&[]);
    let island = Card::from_name("Island").unwrap();
    rules.pair_faces(Card::GrizzlyBears, island);
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Omniscience", Zone::Battlefield);
    let card = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    let free = |face| Action::AnnounceFree {
        card,
        face,
        flash_surcharge: false,
    };
    reject(&mut game, free(CastFace::Back));
    reject(&mut game, Action::AnnounceBack { card });
    let mut land_play = game.clone();
    act(&mut land_play, Action::PlayLandBack { card });
    assert_eq!(land_play.object_view(card).card, island);
    assert!(land_play.state.stack.is_empty());

    game.state.players[p.index()].mana = [0; 6];
    act(&mut game, free(CastFace::Normal));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(card).card, Card::GrizzlyBears);
    assert!(game.on_battlefield(card) && !game.state.land_played);
}

#[test]
fn static_land_permissions_offer_the_chosen_modal_face_from_the_exact_origin() {
    let rules = fixture_rules::activate(&[]);
    let island = Card::from_name("Island").unwrap();
    rules.pair_faces(Card::Forest, island);
    let p = Player::P0;
    for (provider, origin) in [
        ("Glarb, Calamity's Augur", Zone::Library),
        ("Conduit of Worlds", Zone::Graveyard),
    ] {
        let mut game = scenario(p);
        let buried = put(&mut game, p, "Forest", Zone::Library);
        let card = put(&mut game, p, "Forest", origin);
        let action = Action::PlayLandBack { card };
        reject(&mut game, action.clone());
        put(&mut game, p, provider, Zone::Battlefield);
        reject(&mut game, Action::PlayLandBack { card: buried });
        reject(&mut game, Action::AnnounceBack { card });
        assert!(game.legal_actions().contains(&Action::PlayLand { card }));
        if origin == Zone::Graveyard {
            let mut prohibited = game.clone();
            put(
                &mut prohibited,
                p.other(),
                "Soulless Jailer",
                Zone::Battlefield,
            );
            reject(&mut prohibited, action.clone());
        }
        let mut indexed = game.clone();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.object_view(card).card, island);
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
        assert!(game.state.land_played);
    }
}

const RUNESTONE: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::NonlandEntryFromGraveyardOrLibraryProhibited,
            StaticAbilityFragment::CastFromGraveyardOrLibraryProhibited,
        ],
    }],
    ..CardRules::EMPTY
};

const CAST_GRANTS: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::OwnTurnGraveyardFlashbackExceptSubtype("Lesson"),
            StaticAbilityFragment::CastFromLibraryTop(CastFilter::Creature),
        ],
    }],
    ..CardRules::EMPTY
};

const RETURN_GRANT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::GrantUntilEndTurn { ability: 0 }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnGrantedSourceUntapped],
    }],
    ..CardRules::EMPTY
};

const PLANESWALKER_HEXPROOF: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::QualifiedHexproof(
            SourceCharacteristicFilter::Planeswalker,
        )],
    }],
    ..CardRules::EMPTY
};

const TARGETING_PLANESWALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(0),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::Tap(Subject::Targets)],
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn planeswalker_hexproof_checks_the_source_and_its_controller() {
    let walker = Card::from_name("Kaito, Bane of Nightmares").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PLANESWALKER_HEXPROOF),
        (walker, &TARGETING_PLANESWALKER),
    ]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    let planeswalker = put(&mut game, actor, walker.name(), Zone::Hand);
    cast(&mut game, planeswalker, None);
    settle(&mut game);
    let opposing = put(&mut game, actor.other(), "Grizzly Bears", Zone::Battlefield);
    let friendly = put(&mut game, actor, "Grizzly Bears", Zone::Battlefield);
    let shock = put(&mut game, actor, "Shock", Zone::Hand);
    let activation = Action::AnnounceActivate {
        card: planeswalker,
        ability: 0,
        counter_payment: Counters::default(),
    };
    let target = |card| Action::ChooseTarget {
        target: Target::Card(card),
    };
    act(&mut game, activation);
    reject(&mut game, target(opposing));
    act(&mut game, target(friendly));
    if game
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::PayCosts { .. }))
    {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.object_view(friendly).tapped);
    cast(&mut game, shock, Some(Target::Card(opposing)));
    settle(&mut game);
    assert_eq!(game.object_view(opposing).zone, Zone::Graveyard);
}

#[test]
fn granted_death_trigger_returns_the_exact_creature_untapped_to_its_owner() {
    let granting_spell = Card::from_name("Feign Death").unwrap();
    let _rules = fixture_rules::activate(&[(granting_spell, &RETURN_GRANT)]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    let creature = put(
        &mut game,
        actor.other(),
        "Llanowar Elves",
        Zone::Battlefield,
    );
    game.record_control(game.object_ref(creature), actor, None);
    let old = game.object_ref(creature);
    let grant = put(&mut game, actor, "Feign Death", Zone::Hand);
    let lethal = put(&mut game, actor, "Shock", Zone::Hand);
    cast(&mut game, grant, Some(Target::Card(creature)));
    settle(&mut game);
    cast(&mut game, lethal, Some(Target::Card(creature)));
    settle(&mut game);
    let returned = game.object_view(creature);
    assert_ne!(returned.reference, old);
    assert_eq!(returned.zone, Zone::Battlefield);
    assert_eq!(returned.controller, actor.other());
    assert!(!returned.tapped);
    assert_eq!(returned.counters.plus_one, 0);
}

#[test]
fn library_and_graveyard_restrictions_allow_direct_lands_and_hand_casts() {
    let rune = Card::from_name("Goldvein Pick").unwrap();
    let _rules = fixture_rules::activate(&[(rune, &RUNESTONE), (Card::HillGiant, &CAST_GRANTS)]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    put(&mut game, actor, "Hill Giant", Zone::Battlefield);
    let land = put(&mut game, actor, "Forest", Zone::Graveyard);
    let grave_spell = put(&mut game, actor, "Opt", Zone::Graveyard);
    let grave_creature = put(&mut game, actor, "Llanowar Elves", Zone::Graveyard);
    let library_creature = put(&mut game, actor, "Llanowar Elves", Zone::Library);
    let hand_creature = put(&mut game, actor, "Llanowar Elves", Zone::Hand);
    let exile_creature = put(&mut game, actor, "Llanowar Elves", Zone::Exile);
    let library_cast_available = |game: &Game| {
        game.legal_actions().iter().any(|action| match action {
            Action::AnnounceCast { card } | Action::Cast { card, .. } => *card == library_creature,
            _ => false,
        })
    };
    assert!(library_cast_available(&game));
    let flashback = Action::AnnounceGrantedFlashback {
        card: grave_spell,
        flash_surcharge: false,
    };
    assert!(game.legal_actions().contains(&flashback));
    let lock = put(&mut game, actor.other(), "Goldvein Pick", Zone::Battlefield);

    reject(&mut game, flashback.clone());
    assert!(!library_cast_available(&game));
    assert!(game.move_object(land, Zone::Battlefield).moved);
    assert!(!game.move_object(grave_creature, Zone::Battlefield).moved);
    assert!(!game.move_object(library_creature, Zone::Battlefield).moved);
    assert!(game.move_object(exile_creature, Zone::Battlefield).moved);
    cast(&mut game, hand_creature, None);
    settle(&mut game);
    assert_eq!(game.object_view(hand_creature).zone, Zone::Battlefield);

    assert!(game.move_object(lock, Zone::Graveyard).moved);
    assert!(game.move_object(library_creature, Zone::Battlefield).moved);
    assert!(game.legal_actions().contains(&flashback));
}

const CREATURE_ENTRY_LOCK: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CreatureEntryFromGraveyardOrLibraryProhibited],
    }],
    ..CardRules::EMPTY
};

#[test]
fn creature_entry_restriction_uses_the_card_type_in_its_origin_zone() {
    let lock_card = Card::from_name("Goldvein Pick").unwrap();
    let _rules = fixture_rules::activate(&[(lock_card, &CREATURE_ENTRY_LOCK)]);
    let actor = Player::P0;

    for origin in [Zone::Graveyard, Zone::Library] {
        let mut game = scenario(actor);
        let lock = put(
            &mut game,
            actor.other(),
            lock_card.name(),
            Zone::Battlefield,
        );
        let creature = put(&mut game, actor, "Llanowar Elves", origin);
        let artifact = put(&mut game, actor, "Treasure Map", origin);
        let land = put(&mut game, actor, "Forest", origin);
        let exiled_creature = put(&mut game, actor, "Llanowar Elves", Zone::Exile);
        let hand_creature = put(&mut game, actor, "Llanowar Elves", Zone::Hand);

        let original = game.object_ref(creature);
        assert!(
            !game.move_object(creature, Zone::Battlefield).moved,
            "{origin:?}"
        );
        assert_eq!(game.object_ref(creature), original);
        assert_eq!(game.object_view(creature).zone, origin);
        assert!(game.move_object(artifact, Zone::Battlefield).moved);
        assert!(game.move_object(land, Zone::Battlefield).moved);
        assert!(game.move_object(exiled_creature, Zone::Battlefield).moved);
        cast(&mut game, hand_creature, None);
        settle(&mut game);
        assert!(game.on_battlefield(hand_creature));

        assert!(game.move_object(lock, Zone::Graveyard).moved);
        assert!(game.move_object(creature, Zone::Battlefield).moved);
        assert_ne!(game.object_ref(creature), original);
    }
}

#[test]
fn creature_entry_restriction_blocks_face_down_moves_from_library_and_graveyard() {
    const MANIFEST_DREAD: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[Instruction::ManifestDread]),
        ..CardRules::EMPTY
    };
    let lock_card = Card::from_name("Goldvein Pick").unwrap();
    let spell_card = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (lock_card, &CREATURE_ENTRY_LOCK),
        (spell_card, &MANIFEST_DREAD),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(
        &mut game,
        player.other(),
        lock_card.name(),
        Zone::Battlefield,
    );
    let under = put(&mut game, player, "Forest", Zone::Library);
    let top = put(&mut game, player, "Shock", Zone::Library);
    let grave = put(&mut game, player, "Treasure Map", Zone::Graveyard);
    let top_ref = game.object_ref(top);
    let grave_ref = game.object_ref(grave);

    let mut ordinary = game.clone();
    let entry = ordinary.manifest_entry(top_ref, player).unwrap();
    ordinary.stage_entries(vec![entry], None);
    assert_eq!(ordinary.object_ref(top), top_ref);
    assert_eq!(ordinary.object_view(top).zone, Zone::Library);

    let entry = game
        .face_down_entry(grave_ref, player, FaceDownCause::OtherEffect, true)
        .unwrap();
    game.stage_entries(vec![entry], None);
    assert_eq!(game.object_ref(grave), grave_ref);
    assert_eq!(game.object_view(grave).zone, Zone::Graveyard);

    let spell = spawn(&mut game, player, spell_card, Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::ChooseManifest { object: top_ref });
    assert_eq!(game.object_view(top).zone, Zone::Graveyard);
    assert_eq!(game.object_view(under).zone, Zone::Graveyard);
    assert!(game.observe(player).face_down_permanents.is_empty());
}
