//! Face-down casting and the exact payment method for the special action.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardExtras, CardRules},
    cards::*,
    engine::*,
};

const MEGAMORPH_COST: ManaCost = ManaCost::with_symbols(1, &[ChoiceColor::Green]);
const MEGAMORPH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: MEGAMORPH_COST,
            megamorph: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const SAME_COST_DISGUISE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(MEGAMORPH_COST)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const RESTRICTED_MANA: Mana = [0, 0, 0, 0, 0, 1];
const QARSI: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed(RESTRICTED_MANA),
            quality: &ManaQuality {
                restriction: ManaRestriction::FaceDownSpellOrManifestOrMorph,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
    }],
    ..CardRules::EMPTY
};

const AETHER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: false,
            filter: CastFilter::Creature,
            amount: SpellReductionAmount::FaceDownCreature(1),
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        })],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(MEGAMORPH_COST),
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::TurnSourceFaceDown],
    }],
    ..CardRules::EMPTY
};

fn manifest(game: &mut Game, card: Card, cause: FaceDownCause) -> ObjectRef {
    let player = game.actor().unwrap();
    let library = spawn(game, player, card, Zone::Library);
    let movement = game
        .face_down_entry(game.object_ref(library), player, cause, false)
        .unwrap();
    game.stage_entries(vec![movement], None);
    assert!(!game.advance_entries());
    game.observe(player)
        .face_down_permanents
        .last()
        .unwrap()
        .object
}

fn activate_qarsi(producer: CardId) -> Action {
    Action::ActivateMana {
        card: producer,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: RESTRICTED_MANA,
    }
}

#[test]
fn equal_cost_manifest_and_megamorph_routes_fork_and_restore() {
    let physical = Card::from_name("Grizzly Bears").unwrap();
    let _fixture = fixture_rules::activate(&[(physical, &MEGAMORPH)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let object = manifest(&mut game, physical, FaceDownCause::Manifest);
        game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 1];
        assert_eq!(
            game.observe(player).face_down_permanents[0].underlying,
            Some(physical)
        );
        assert_eq!(
            game.observe(player.other()).face_down_permanents[0].underlying,
            None
        );

        let printed = Action::BeginFaceUp {
            object,
            cost: MEGAMORPH_COST,
        };
        let mega = Action::BeginMorphFaceUp {
            object,
            cost: MEGAMORPH_COST,
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &mega)
            .unwrap();
        assert_eq!(
            serde_json::from_value::<Action>(serde_json::to_value(&mega).unwrap()).unwrap(),
            mega,
        );
        let checkpoint = game.snapshot();
        let mut printed_branch = game.clone();
        let mut indexed = game.clone();
        let mut effect_branch = game.clone();
        assert!(effect_branch.turn_manifest_face_up(object, player));
        assert_eq!(
            effect_branch.counter_count(object.card, CounterKind::PlusOne),
            0
        );
        act(&mut printed_branch, printed);
        act(&mut game, mega);
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        assert_eq!(indexed.snapshot(), game.snapshot());

        let pay = Action::PayFaceUp {
            payment: [0, 0, 0, 0, 1, 1],
        };
        act(&mut printed_branch, pay.clone());
        act(&mut game, pay);
        assert_eq!(game.object_ref(object.card), object);
        assert_eq!(printed_branch.object_ref(object.card), object);
        assert!(game.state.stack.is_empty());
        assert_eq!(
            printed_branch.counter_count(object.card, CounterKind::PlusOne),
            0
        );
        assert_eq!(game.counter_count(object.card, CounterKind::PlusOne), 1);
        assert_eq!(game.object_view(object.card).card, physical);
        assert_eq!(stats(&game, object.card), (3, 3));

        act(&mut indexed, Action::AbortFaceUpPayment);
        assert!(indexed.is_face_down(object));
        assert_eq!(
            indexed.observe(player.other()).face_down_permanents[0].underlying,
            Some(physical)
        );
        assert_eq!(
            indexed.state.players[player.index()].mana,
            [0, 0, 0, 0, 1, 1]
        );
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(
            indexed.observe(player.other()).face_down_permanents[0].underlying,
            None
        );
    }
}

#[test]
fn qarsi_funds_face_down_casts_and_only_the_matching_turn_up_routes() {
    let physical = Card::from_name("Grizzly Bears").unwrap();
    let producer_card = Card::from_name("Horned Turtle").unwrap();
    let disguise_card = Card::from_name("Llanowar Elves").unwrap();
    let other_morph = Card::from_name("Elvish Mystic").unwrap();
    let _fixture = fixture_rules::activate(&[
        (physical, &MEGAMORPH),
        (other_morph, &MEGAMORPH),
        (producer_card, &QARSI),
        (disguise_card, &SAME_COST_DISGUISE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let producer = spawn(&mut game, player, producer_card, Zone::Battlefield);
    let printed = spawn(&mut game, player, physical, Zone::Hand);
    let copied = spawn(&mut game, player, other_morph, Zone::Hand);
    let disguise = spawn(&mut game, player, disguise_card, Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut game, Action::AnnounceCast { card: printed });
    let mut same_public = game.clone();
    let mut disguised = game.clone();
    act(&mut game, Action::AnnounceMorph { card: printed });
    act(&mut same_public, Action::AnnounceMorph { card: copied });
    act(&mut disguised, Action::AnnounceDisguise { card: disguise });
    for fork in [&mut game, &mut same_public, &mut disguised] {
        act(fork, activate_qarsi(producer));
        assert!(
            fork.observe(player).mana_lots.iter().any(|lot| {
                lot.restriction == ManaRestrictionView::FaceDownSpellOrManifestOrMorph
            })
        );
        act(
            fork,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 0, 3],
            },
        );
    }
    let public = |game: &Game| serde_json::to_value(game.observe(player.other())).unwrap();
    assert_eq!(public(&game), public(&same_public));
    let face = game.observe(player.other()).face_down_spells[0];
    assert_eq!(face.cause, FaceDownCause::Morph);
    assert_eq!(face.underlying, None);
    assert_eq!(game.object_view(face.object.card).colors, 0);
    assert_eq!(game.object_view(face.object.card).name, "");
    assert!(game.state.stack.last().unwrap().cast.unwrap().method == CastMethod::Morph);
    settle(&mut game);
    settle(&mut same_public);
    assert_eq!(public(&game), public(&same_public));
    let object = game.observe(player).face_down_permanents[0].object;
    assert_eq!(
        game.observe(player).face_down_permanents[0].underlying,
        Some(physical)
    );
    assert_eq!(
        same_public.observe(player).face_down_permanents[0].underlying,
        Some(other_morph)
    );
    assert_eq!(stats(&game, object.card), (2, 2));

    let mut game = scenario(player);
    let producer = spawn(&mut game, player, producer_card, Zone::Battlefield);
    let cloaked = manifest(&mut game, physical, FaceDownCause::Cloak);
    let manifested = manifest(&mut game, physical, FaceDownCause::Manifest);
    let disguised = manifest(&mut game, disguise_card, FaceDownCause::Disguise);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 0];
    let printed = |object| Action::BeginFaceUp {
        object,
        cost: MEGAMORPH_COST,
    };
    reject(&mut game, printed(cloaked));
    reject(&mut game, printed(disguised));
    let mut branch = game.clone();
    act(
        &mut game,
        Action::BeginMorphFaceUp {
            object: cloaked,
            cost: MEGAMORPH_COST,
        },
    );
    act(&mut branch, printed(manifested));
    for fork in [&mut game, &mut branch] {
        act(fork, activate_qarsi(producer));
        act(
            fork,
            Action::PayFaceUp {
                payment: [0, 0, 0, 0, 1, 1],
            },
        );
    }
    assert_eq!(game.counter_count(cloaked.card, CounterKind::PlusOne), 1);
    assert_eq!(
        branch.counter_count(manifested.card, CounterKind::PlusOne),
        0
    );
}

#[test]
fn aether_discounts_each_face_down_cast_and_turns_in_place() {
    let physical = Card::from_name("Grizzly Bears").unwrap();
    let enchantment = Card::from_name("Moldervine Reclamation").unwrap();
    let _fixture = fixture_rules::activate(&[(physical, &MEGAMORPH), (enchantment, &AETHER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let aether = spawn(&mut game, player, enchantment, Zone::Battlefield);
    let other = spawn(&mut game, player, enchantment, Zone::Battlefield);
    let morph = spawn(&mut game, player, physical, Zone::Hand);
    let disguise = put(&mut game, player, "Bubble Smuggler", Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];

    let mut normal = game.clone();
    reject(&mut normal, Action::AnnounceCast { card: morph });
    let mut branch = game.clone();
    act(&mut branch, Action::AnnounceMorph { card: morph });
    act(
        &mut branch,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    act(&mut game, Action::AnnounceDisguise { card: disguise });
    act(
        &mut game,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    settle(&mut game);

    let source = game.object_ref(aether);
    game.state.objects[aether as usize].tapped = true;
    game.set_counters(aether, Counters::of(CounterKind::PlusOne, 1));
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 1];
    choose(
        &mut game,
        |action| matches!(action, Action::Activate { card, .. } | Action::AnnounceActivate { card, .. } if *card == aether),
    );
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    settle(&mut game);
    let turned = game.object_view(aether);
    assert_eq!(turned.reference, source);
    assert!(turned.is_creature() && turned.tapped);
    assert_eq!(stats(&game, aether), (3, 3));
    let own_and_public = [player, player.other()].map(|viewer| {
        game.observe(viewer)
            .face_down_permanents
            .into_iter()
            .find(|face| face.object == source)
            .unwrap()
    });
    assert_eq!(own_and_public[0], own_and_public[1]);
    assert_eq!(own_and_public[0].underlying, Some(enchantment));
    assert_eq!(own_and_public[0].cause, FaceDownCause::OtherEffect);
    assert_eq!(game.object_view(other).card, enchantment);

    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut game, Action::AnnounceMorph { card: morph });
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut game, Action::AnnounceMorph { card: morph });
}

const MUTATOR: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::MUTATE,
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[MEGAMORPH_COST],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn mutate_on_top(game: &mut Game, lower: ObjectRef, top: Card) {
    let player = game.actor().unwrap();
    let mutator = spawn(game, player, top, Zone::Hand);
    act(
        game,
        Action::AnnounceMutate {
            card: mutator,
            face: CastFace::Normal,
            cost: MEGAMORPH_COST,
            origin: PaidCastOrigin::Ordinary,
            flash_surcharge: false,
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(lower.card),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
    act(game, Action::Pass);
    act(game, Action::Pass);
    act(game, Action::ChooseMutationPlacement { on_top: true });
    settle(game);
}

#[test]
fn turning_down_a_merged_permanent_retains_each_components_knowledge() {
    let physical = Card::from_name("Hill Giant").unwrap();
    let top = Card::from_name("Grizzly Bears").unwrap();
    let _fixture = fixture_rules::activate(&[(top, &MUTATOR)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let lower = manifest(&mut game, physical, FaceDownCause::Manifest);
    mutate_on_top(&mut game, lower, top);
    let observed = game.observe(player.other());
    assert_eq!(observed.merged_permanents[0].components[0].card, Some(top));
    assert_eq!(observed.merged_permanents[0].components[1].card, None);

    game.turn_permanent_face_down(lower);
    let observed = game.observe(player.other());
    let parts = &observed.merged_permanents[0].components;
    assert_eq!(parts[0].card, Some(top));
    assert_eq!(parts[1].card, None);
    assert!(parts.iter().all(|part| part.face_down));
    assert_eq!(
        game.observe(player).merged_permanents[0].components[1].card,
        Some(physical)
    );
    assert_eq!(game.object_ref(lower.card), lower);
    mutate_on_top(&mut game, lower, top);
    let public = game.observe(player.other());
    let parts = &public.merged_permanents[0].components;
    assert_eq!(parts.len(), 3);
    assert_eq!((parts[0].card, parts[0].face_down), (Some(top), false));
    assert_eq!((parts[1].card, parts[1].face_down), (Some(top), true));
    assert_eq!((parts[2].card, parts[2].face_down), (None, true));
    assert_eq!(
        game.observe(player).merged_permanents[0].components[2].card,
        Some(physical)
    );
}

#[test]
fn concealing_a_second_time_shows_the_public_top_and_splits_the_original_manifest() {
    let physical = Card::HillGiant;
    let top = Card::GrizzlyBears;
    let _fixture = fixture_rules::activate(&[(top, &MUTATOR)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let lower = manifest(&mut game, physical, FaceDownCause::Manifest);
    mutate_on_top(&mut game, lower, top);
    game.turn_permanent_face_down(lower);
    for viewer in [player, player.other()] {
        let observed = game.observe(viewer);
        assert_eq!(observed.face_down_permanents[0].underlying, Some(top));
        assert_eq!(
            observed.merged_permanents[0].components[1].card,
            (viewer == player).then_some(physical)
        );
    }
    let removal = put(&mut game, player, "Murder", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(lower.card)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let order = game.observe(player).merge_ordering_choice.unwrap();
    assert_eq!(order.destination, Zone::Graveyard);
    assert_eq!(order.components.len(), 2);
    assert!(game.observe(player.other()).merge_ordering_choice.is_none());
    act(&mut game, Action::ChooseMergeOrder { first: lower });
    settle(&mut game);
    assert_eq!(game.object_view(lower.card).zone, Zone::Graveyard);
    assert_eq!(game.object_view(lower.card).card, physical);
    assert!(game.observe(player).face_down_permanents.is_empty());
}

fn token_copy(game: &mut Game, player: Player, recipe: CopyRecipe) -> ObjectRef {
    let id = game.state.objects.len() as CardId;
    game.stage_copy_creation(player, recipe, 1);
    game.advance_replacements(true);
    game.advance_entries();
    assert!(game.object_view(id).is_token());
    game.object_ref(id)
}

#[test]
fn turning_down_a_token_uses_its_own_face_structure() {
    use rustmage_core::engine::copies::CopyFaces;

    let jace = Card::from_name("Jace, Vryn's Prodigy").unwrap();
    let player = Player::P0;
    for double_faced in [true, false] {
        let mut game = scenario(player);
        let mut recipe = CopyRecipe::new(jace);
        if !double_faced {
            recipe = recipe.with_faces(CopyFaces::Single);
        }
        let token = token_copy(&mut game, player, recipe);
        let checkpoint = game.snapshot();
        game.turn_permanent_face_down(token);
        assert_eq!(game.object_ref(token.card), token);
        assert_eq!(game.is_face_down(token), !double_faced);
        if double_faced {
            assert_eq!(game.snapshot(), checkpoint);
        }
    }
}

#[test]
fn a_concealed_double_faced_component_blocks_turning_down_without_a_reveal() {
    let jace = Card::from_name("Jace, Vryn's Prodigy").unwrap();
    let top = Card::from_name("Grizzly Bears").unwrap();
    let _fixture = fixture_rules::activate(&[(top, &MUTATOR)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let lower = manifest(&mut game, jace, FaceDownCause::Manifest);
    mutate_on_top(&mut game, lower, top);
    assert_eq!(game.object_view(lower.card).name, top.name());
    let public = game.observe(player.other());
    assert_eq!(public.merged_permanents[0].components[1].card, None);

    let checkpoint = game.snapshot();
    game.turn_permanent_face_down(lower);
    assert_eq!(game.snapshot(), checkpoint);
    assert_eq!(
        game.observe(player.other()).merged_permanents[0].components[1].card,
        None
    );
    assert_eq!(
        game.observe(player).merged_permanents[0].components[1].card,
        Some(jace)
    );
}

#[test]
fn a_merged_token_anchor_keeps_its_own_face_structure() {
    use rustmage_core::engine::copies::CopyFaces;

    let horror = Card::from_name("Thing in the Ice").unwrap();
    let top = Card::from_name("Grizzly Bears").unwrap();
    let _fixture = fixture_rules::activate(&[(top, &MUTATOR)]);
    let player = Player::P0;
    for double_faced in [true, false] {
        let mut game = scenario(player);
        let mut recipe = CopyRecipe::new(horror);
        if !double_faced {
            recipe = recipe.with_faces(CopyFaces::Single);
        }
        let token = token_copy(&mut game, player, recipe);
        mutate_on_top(&mut game, token, top);
        assert_eq!(game.object_view(token.card).name, top.name());
        let checkpoint = game.snapshot();
        game.turn_permanent_face_down(token);
        assert_eq!(game.is_face_down(token), !double_faced);
        if double_faced {
            assert_eq!(game.snapshot(), checkpoint);
        }
    }
}

#[test]
fn an_earlier_copy_layer_preserves_a_concealed_components_privacy_until_reveal() {
    let physical = Card::HillGiant;
    let top = Card::GrizzlyBears;
    let earlier = Card::from_name("Bear Cub").unwrap();
    let _fixture = fixture_rules::activate(&[
        (top, &MUTATOR),
        (physical, &MEGAMORPH),
        (earlier, &MEGAMORPH),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let lower = manifest(&mut game, physical, FaceDownCause::Manifest);
    game.apply_temporary_copy(lower, CopyRecipe::new(earlier), CopyDeadline::EndOfTurn);
    mutate_on_top(&mut game, lower, top);
    game.turn_permanent_face_down(lower);
    let public = game.observe(player.other());
    assert_eq!(public.merged_permanents[0].components[1].card, None);
    let host = public
        .objects
        .iter()
        .find(|object| object.reference == lower)
        .unwrap();
    let copy = host.temporary_copy.as_ref().unwrap();
    assert_ne!(copy.physical_card, physical);
    assert_eq!(copy.layers.len(), 1);
    assert_ne!(copy.layers[0].recipe.definition, physical);

    let action = Action::BeginMorphFaceUp {
        object: lower,
        cost: MEGAMORPH_COST,
    };
    assert!(game.legal_actions().contains(&action));
    act(&mut game, action);
    choose(&mut game, |a| matches!(a, Action::PayFaceUp { .. }));
    settle(&mut game);
    assert!(!game.is_face_down(lower));
    let public = game.observe(player.other());
    assert_eq!(
        public.merged_permanents[0].components[1].card,
        Some(physical)
    );
    let host = public
        .objects
        .iter()
        .find(|object| object.reference == lower)
        .unwrap();
    assert_eq!(
        host.temporary_copy.as_ref().unwrap().layers[0]
            .recipe
            .definition,
        earlier
    );
    assert_eq!(host.card, top);
    assert!(game.expire_temporary_copies(true));
    assert_eq!(game.object_view(lower.card).name, "Grizzly Bears");
}
