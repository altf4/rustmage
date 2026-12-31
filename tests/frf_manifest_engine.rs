//! Plain manifest, private selection, and shuffled face-down cohorts.
use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules, one},
        *,
    },
    engine::*,
};

const GRANTED: Keywords = Keywords::FLYING.union(Keywords::LIFELINK);

const FORM: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEnters,
        &[
            Instruction::BecomeCreatureAura,
            Instruction::CaptureEntryResult,
            Instruction::ManifestLibraryTop,
            Instruction::AttachSourceAuraTo(AttachmentRecipient::EntryResult),
        ],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentKeywords(GRANTED)],
    }],
    ..CardRules::EMPTY
};

const SHIFT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::EXILE,
            Instruction::ManifestLibraryTopForTargetController,
        ],
    ),
    ..CardRules::EMPTY
};

const COUNTERS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CaptureEntryResult,
            Instruction::ManifestLibraryTop,
            Instruction::PutEntryResultCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::ChosenX,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const GRAVEYARD_PILE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::ManifestShuffledTargetGraveyardCreatures],
    ),
    ..CardRules::EMPTY
};

const SOURCE_PILE: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEnters,
        &[Instruction::ManifestShuffledSourceAndLibraryTop],
    )],
    ..CardRules::EMPTY
};

const CHOOSE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::OptionalBottom,
            },
            look: LibraryLook::Fixed(2),
            destination: LibraryPickDestination::Manifest,
            public: false,
            maximum_mana_value: None,
        })],
    ),
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn empty_library(game: &mut Game, player: Player) {
    let original = game.state.players[player.index()].library.clone();
    for &id in &original {
        game.move_object(id, Zone::Exile);
    }
}

#[test]
fn a_form_becomes_an_aura_only_on_resolution_and_enchants_the_exact_face_down_entrant() {
    let form = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(form, &FORM)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let top = put(&mut game, player, "Bear Cub", Zone::Library);
    let source = spawn(&mut game, player, form, Zone::Hand);
    cast(&mut game, source, None);
    passes(&mut game);
    let entering = game.object_ref(source);
    assert!(!game.has_subtype(source, "Aura"));
    assert!(!game.object_view(source).has_subtype("Aura"));
    assert_eq!(game.object_view(top).zone, Zone::Library);
    let mut gone = game.clone();
    gone.move_object(source, Zone::Graveyard);
    settle(&mut gone);
    assert_eq!(gone.object_view(top).zone, Zone::Battlefield);
    assert!(!gone.keywords(top).intersects(GRANTED));

    settle(&mut game);
    let bearer = game.object_ref(top);
    assert!(game.has_subtype(source, "Aura"));
    assert!(game.object_view(source).has_subtype("Aura"));
    assert_eq!(game.object_view(source).attached_to, Some(bearer));
    assert!(game.keywords(top).contains(GRANTED));
    for viewer in [player, player.other()] {
        let view = game.observe(viewer);
        let aura = view
            .objects
            .iter()
            .find(|row| row.reference == entering)
            .unwrap();
        assert!(aura.has_subtype("Aura"));
        assert_eq!(aura.attached_to, Some(bearer));
        let creature = view
            .objects
            .iter()
            .find(|row| row.reference == bearer)
            .unwrap();
        assert!(creature.keywords.contains(GRANTED));
        let hidden = &view.face_down_permanents[0];
        assert_eq!(hidden.object, bearer);
        assert_eq!(hidden.underlying.is_some(), viewer == player);
    }
    choose(
        &mut game,
        |action| matches!(action, Action::BeginFaceUp { object, .. } if *object == bearer),
    );
    choose(&mut game, |action| {
        matches!(action, Action::PayFaceUp { .. })
    });
    assert!(game.observe(player.other()).face_down_permanents.is_empty());
    assert_eq!(game.object_ref(top), bearer);
    assert_eq!(game.object_view(source).attached_to, Some(bearer));
    assert!(game.keywords(top).contains(GRANTED));
    game.change_controller(bearer, player.other());
    game.state_based_actions();
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    game.move_object(top, Zone::Exile);
    game.state_based_actions();
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert!(!game.has_subtype(source, "Aura"));

    let mut empty = scenario(player);
    empty_library(&mut empty, player);
    let source = spawn(&mut empty, player, form, Zone::Hand);
    cast(&mut empty, source, None);
    settle(&mut empty);
    assert_eq!(empty.object_view(source).zone, Zone::Graveyard);
}

#[test]
fn form_subtypes_share_one_exact_aura_index_per_immutable_visit() {
    use rustmage_core::engine::ability_world::CharacteristicWorld;

    let form = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(form, &FORM)]);
    let p = Player::P0;
    for (population, granted) in [(40, 1), (171, 8), (171, 170)] {
        let mut game = scenario(p);
        let bearer = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        // Only the resolved Forms have acquired the subtype. Unresolved
        // copies of the same enchantment exercise negative lookups too.
        let forms: Vec<_> = (0..population)
            .map(|_| spawn(&mut game, p, form, Zone::Battlefield))
            .collect();
        let resolve = |game: &mut Game, id: CardId| {
            game.become_creature_aura(game.object_ref(id));
            game.state.objects[id as usize].attached_to = Some(game.object_ref(bearer));
        };
        for &id in &forms[..granted] {
            resolve(&mut game, id);
        }
        for count in [granted, granted + 1] {
            if count > granted {
                resolve(&mut game, forms[granted]);
            }
            ability_evaluation::during_visit(&game, || {
                let query = game.characteristic_query();
                Game::take_relation_reads();
                Game::limit_next_legality_check(100 * game.state.objects.len());
                game.check_work(|| {
                    for (i, &id) in forms.iter().enumerate() {
                        assert_eq!(query.subtypes(id).has(form, "Aura"), i < count);
                    }
                })
                .expect("bounded subtype lookup across Form Auras");
                let reads = Game::take_relation_reads();
                assert!(reads <= count, "{reads} rows for {count} resolved Forms");
            });
        }
    }
}

#[test]
fn manifest_uses_the_exiled_creatures_last_controller_and_does_not_manifest_dread() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SHIFT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let target = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.change_controller(game.object_ref(target), player.other());
    let second = put(&mut game, player.other(), "Shock", Zone::Library);
    let top = put(&mut game, player.other(), "Grizzly Bears", Zone::Library);
    let card = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, card, Some(Target::Card(target)));
    let mut illegal = game.clone();
    illegal.move_object(target, Zone::Hand);
    settle(&mut illegal);
    assert_eq!(illegal.object_view(top).zone, Zone::Library);
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Exile);
    assert_eq!(game.object_view(second).zone, Zone::Library);
    assert_eq!(game.object_view(top).controller, player.other());
    let rows = game.observe(player).face_down_permanents;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].cause, FaceDownCause::Manifest);
    assert_eq!(rows[0].underlying, None);
    assert_eq!(
        game.observe(player.other()).face_down_permanents[0].underlying,
        Card::from_name("Grizzly Bears")
    );
}

#[test]
fn plain_manifest_places_the_chosen_x_counters_after_entry() {
    let spell = Card::from_name("Damnable Pact").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &COUNTERS)]);
    let player = Player::P1;
    for value in [0, 3] {
        let mut game = scenario(player);
        let top = put(&mut game, player, "Shock", Zone::Library);
        let card = spawn(&mut game, player, spell, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card });
        act(&mut game, Action::ChooseX { value });
        pay(&mut game);
        settle(&mut game);
        assert_eq!(
            game.counter_count(top, CounterKind::PlusOne),
            u64::from(value)
        );
        let size = i128::from(value) + 2;
        assert_eq!(stats(&game, top), (size, size));
    }
}

#[test]
fn shuffled_creature_pile_obscures_slots_and_preserves_owner_and_controller() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &GRAVEYARD_PILE)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let owner = player.other();
    let first = put(&mut game, owner, "Grizzly Bears", Zone::Graveyard);
    let second = put(&mut game, owner, "Hill Giant", Zone::Graveyard);
    let instant = put(&mut game, owner, "Shock", Zone::Graveyard);
    let own = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let card = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, card, Some(Target::Player(owner)));
    let mut replay = game.clone();
    settle(&mut game);
    settle(&mut replay);
    let private = game.observe(player).face_down_permanents;
    assert_eq!(private, replay.observe(player).face_down_permanents);
    assert_eq!(private.len(), 2);
    for name in ["Hill Giant", "Grizzly Bears"] {
        assert!(
            private
                .iter()
                .any(|row| row.underlying == Card::from_name(name))
        );
    }
    for row in game.observe(owner).face_down_permanents {
        assert_eq!(row.underlying, None);
        assert_eq!(row.cause, FaceDownCause::Manifest);
        assert!(![first, second].contains(&row.object.card));
        let view = game.object_view(row.object.card);
        assert_eq!((view.owner, view.controller), (owner, player));
        assert_eq!(stats(&game, view.id), (2, 2));
    }
    for id in [instant, own] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
}

#[test]
fn shuffled_source_pile_uses_an_independent_library_move_when_the_source_has_left() {
    let source = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(source, &SOURCE_PILE)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let top = put(&mut game, player, "Shock", Zone::Library);
    let card = spawn(&mut game, player, source, Zone::Hand);
    cast(&mut game, card, None);
    passes(&mut game);
    let mut gone = game.clone();
    gone.move_object(card, Zone::Hand);
    settle(&mut gone);
    assert_eq!(gone.object_view(card).zone, Zone::Hand);
    let single = gone.observe(player).face_down_permanents;
    assert_eq!(single.len(), 1);
    assert_eq!(single[0].underlying, Card::from_name("Shock"));
    settle(&mut game);
    let public = game.observe(player.other()).face_down_permanents;
    assert_eq!(public.len(), 2);
    for row in public {
        assert!(![card, top].contains(&row.object.card));
        assert_eq!(row.underlying, None);
        assert_eq!(row.cause, FaceDownCause::Manifest);
    }
}

#[test]
fn private_manifest_precedes_the_exact_remainders_top_or_bottom_choice() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &CHOOSE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let outside = put(&mut game, player, "Island", Zone::Library);
    let second = put(&mut game, player, "Bear Cub", Zone::Library);
    let top = put(&mut game, player, "Shock", Zone::Library);
    let card = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, card, None);
    passes(&mut game);
    assert_eq!(
        game.observe(player)
            .library_selection
            .unwrap()
            .remaining
            .len(),
        2
    );
    assert!(game.observe(player.other()).library_selection.is_none());
    reject(&mut game, Action::FinishLibrarySelection);
    reject(&mut game, Action::SelectLibrary { card: outside });
    let mut alternate = game.clone();
    for (branch, chosen, other) in [(&mut game, top, second), (&mut alternate, second, top)] {
        act(branch, Action::SelectLibrary { card: chosen });
        act(branch, Action::FinishLibrarySelection);
        let private = branch.observe(player);
        assert_eq!(private.library_selection.unwrap().remaining[0].id, other);
        assert_eq!(private.face_down_permanents.len(), 1);
        assert_eq!(
            private.face_down_permanents[0].cause,
            FaceDownCause::Manifest
        );
        assert!(branch.observe(player.other()).library_selection.is_none());
        reject(branch, Action::OrderLibraryBottom { card: chosen });
    }
    assert_eq!(
        game.observe(player.other()).face_down_permanents,
        alternate.observe(player.other()).face_down_permanents
    );
    act(&mut game, Action::OrderLibraryBottom { card: second });
    settle(&mut game);
    let library = &game.state.players[player.index()].library;
    assert_eq!(library.first(), Some(&second));
    assert_eq!(library.last(), Some(&outside));
    act(&mut alternate, Action::FinishLibrarySelection);
    settle(&mut alternate);
    assert_eq!(
        alternate.state.players[player.index()].library.last(),
        Some(&top)
    );
    for count in 0..=1 {
        let mut short = scenario(player);
        empty_library(&mut short, player);
        if count == 1 {
            put(&mut short, player, "Island", Zone::Library);
        }
        let card = spawn(&mut short, player, spell, Zone::Hand);
        cast(&mut short, card, None);
        settle(&mut short);
        assert_eq!(short.observe(player).face_down_permanents.len(), count);
    }
}
