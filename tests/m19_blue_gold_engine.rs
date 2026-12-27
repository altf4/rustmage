//! Shared engine behavior used by blue and multicolor Core Set 2019 cards.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, object, one};
use rustmage_core::engine::entry_devour::EntryReplacementEffectKind;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

const OPPONENT_HIT: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtDamageToOpponent,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayDraw { skip: 2 },
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::Discard(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};

const CREATURE_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[Instruction::PermanentsDealPowerDamage {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            exclude_source: false,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn exact_source_observes_combat_and_noncombat_damage_only_to_its_opponent() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &OPPONENT_HIT),
        (Card::Shock, &CREATURE_DAMAGE),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut base = scenario(player);
        let bear = spawn(&mut base, player, Card::GrizzlyBears, Zone::Battlefield);
        let giant = put(&mut base, opponent, "Hill Giant", Zone::Battlefield);
        let spell = spawn(&mut base, player, Card::Shock, Zone::Hand);

        for target in [Target::Player(player), Target::Card(giant)] {
            let mut excluded = base.clone();
            cast(&mut excluded, spell, Some(target));
            pass_pair(&mut excluded);
            assert!(excluded.state.stack.is_empty());
        }

        let mut prevented = base.clone();
        let wanderer = put(&mut prevented, opponent, "The Wanderer", Zone::Battlefield);
        prevented.add_counter(wanderer, CounterKind::Loyalty, 5);
        cast(&mut prevented, spell, Some(Target::Player(opponent)));
        pass_pair(&mut prevented);
        assert!(prevented.state.stack.is_empty());
        assert_eq!(prevented.state.players[opponent.index()].life, 20);

        let mut noncombat = base.clone();
        cast(&mut noncombat, spell, Some(Target::Player(opponent)));
        pass_pair(&mut noncombat);
        assert_eq!(noncombat.state.stack.len(), 1);
        let packet = noncombat.state.stack.last().unwrap();
        let hit = packet.damage_event.unwrap();
        assert_eq!(hit.dealer, Some(noncombat.object_ref(bear)));
        assert_eq!(hit.player, opponent);
        assert_eq!(hit.amount, 2);
        assert!(!hit.combat);
        pass_pair(&mut noncombat);
        act(&mut noncombat, Action::ChooseOptional { accept: true });
        choose(&mut noncombat, |action| {
            matches!(action, Action::Discard { .. })
        });
        assert_eq!(
            noncombat.state.players[player.index()].cards_drawn_this_turn,
            1
        );

        base.state.step = Step::Attackers;
        base.state.pending = Pending::Attackers;
        act(&mut base, Action::Attack { card: bear });
        act(&mut base, Action::FinishAttackers);
        pass_pair(&mut base);
        act(&mut base, Action::FinishBlockers);
        pass_pair(&mut base);
        let combat_hit = base.state.stack.last().unwrap().damage_event.unwrap();
        assert_eq!(combat_hit.dealer, Some(base.object_ref(bear)));
        assert_eq!(combat_hit.player, opponent);
        assert!(combat_hit.combat);
        pass_pair(&mut base);
        act(&mut base, Action::ChooseOptional { accept: false });
        assert_eq!(base.state.players[player.index()].cards_drawn_this_turn, 0);
    }
}

const MILL_AND_COUNT_GRAVEYARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        &[
            Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(3)),
            Instruction::DrawScaled(
                PlayerSet::Controller,
                AmountValue::MilledGraveyardCardKinds(2),
            ),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn mill_graveyard_kind_count_ignores_cards_redirected_to_public_exile() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &MILL_AND_COUNT_GRAVEYARD)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut base = scenario(player);
    let spell = spawn(&mut base, player, Card::Shock, Zone::Hand);
    let old_land = put(&mut base, opponent, "Forest", Zone::Graveyard);
    let lands = [
        put(&mut base, opponent, "Island", Zone::Library),
        put(&mut base, opponent, "Mountain", Zone::Library),
    ];
    let nonland = put(&mut base, opponent, "Cancel", Zone::Library);
    let mut redirected = base.clone();
    put(&mut redirected, player, "Rest in Peace", Zone::Battlefield);
    for (mut game, destination, draws) in [(base, Zone::Graveyard, 2), (redirected, Zone::Exile, 0)]
    {
        cast(&mut game, spell, Some(Target::Player(opponent)));
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            draws
        );
        assert_eq!(game.object_view(old_land).zone, Zone::Graveyard);
        for card in lands.into_iter().chain([nonland]) {
            assert_eq!(game.object_view(card).zone, destination);
        }
    }
}

const EXILE_ABOVE_BOTTOM: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        &[Instruction::ExileLibrariesExceptBottom(PlayerSet::Targeted)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn target_players_library_exile_keeps_the_exact_bottom_and_is_face_up() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &EXILE_ABOVE_BOTTOM)]);
    let caster = Player::P0;
    for target in [caster, caster.other()] {
        for size in [0, 1, 4] {
            let mut game = scenario(caster);
            let hand_spell = spawn(&mut game, caster, Card::Shock, Zone::Hand);
            let original: Vec<_> = game.state.players[target.index()].library.to_vec();
            for &card in &original[size..] {
                game.move_object(card, Zone::Hand);
            }
            let kept = original[..size].first().map(|&card| game.object_ref(card));
            let other = game.state.players[target.other().index()].library.clone();
            let to_exile = original[..size].iter().skip(1).copied();
            cast(&mut game, hand_spell, Some(Target::Player(target)));
            settle(&mut game);
            assert_eq!(
                game.state.players[target.index()].library.as_slice(),
                kept.as_ref()
                    .map_or(&[][..], |object| std::slice::from_ref(&object.card))
            );
            assert_eq!(game.state.players[target.other().index()].library, other);
            if let Some(kept) = kept {
                assert_eq!(game.object_ref(kept.card), kept);
            }
            for card in to_exile {
                let view = game.observe(target.other());
                let exiled = view.objects.iter().find(|row| row.id == card).unwrap();
                assert_eq!(exiled.zone, Zone::Exile);
                assert_eq!(exiled.card, Card::Forest);
            }
        }
    }
}

const TOP_PLAY_OR_EXILE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::RevealLibraryTopPlayFreeElseExile],
    ),
    ..CardRules::EMPTY
};

#[test]
fn revealed_library_play_keeps_its_exact_exile_or_paid_land_result() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &TOP_PLAY_OR_EXILE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Island", Zone::Library);
    let card = spawn(&mut game, player, Card::Shock, Zone::Hand);
    cast(&mut game, card, None);
    pass_pair(&mut game);
    let object = game.object_ref(land);
    for viewer in [player, player.other()] {
        let view = game.observe(viewer).library_cast_look.unwrap();
        assert!(view.public);
        assert_eq!(view.cards.len(), 1);
        assert_eq!(view.cards[0].reference, object);
    }

    let mut declined = game.clone();
    act(&mut declined, Action::FinishResolutionCasts);
    assert_eq!(declined.object_view(land).zone, Zone::Exile);
    assert!(!declined.state.land_played);

    act(&mut game, Action::PlayLand { card: land });
    assert!(game.state.land_played);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert!(game.state.resolving.is_none());
    assert!(game.observe(player.other()).library_cast_look.is_none());

    let mut needs_choice = scenario(player);
    let land = put(&mut needs_choice, player, "Watery Grave", Zone::Library);
    let spell = spawn(&mut needs_choice, player, Card::Shock, Zone::Hand);
    cast(&mut needs_choice, spell, None);
    pass_pair(&mut needs_choice);
    act(&mut needs_choice, Action::PlayLand { card: land });
    assert_eq!(needs_choice.decision_kind(), Some(DecisionKind::EntryLife));
    let land_played = needs_choice.state.land_played;
    assert!(land_played);
    assert!(needs_choice.state.resolving.is_some());
    assert!(
        needs_choice
            .observe(player.other())
            .library_cast_look
            .is_none()
    );
    act(&mut needs_choice, Action::ChooseEntryLife { pay: false });
    assert_eq!(needs_choice.object_view(land).zone, Zone::Battlefield);
    assert!(needs_choice.object_view(land).tapped);
    assert!(needs_choice.state.resolving.is_none());

    let mut off_turn = scenario(player.other());
    let land = put(&mut off_turn, player, "Mountain", Zone::Library);
    let card = spawn(&mut off_turn, player, Card::Shock, Zone::Hand);
    act(&mut off_turn, Action::Pass);
    cast(&mut off_turn, card, None);
    pass_pair(&mut off_turn);
    assert_eq!(off_turn.object_view(land).zone, Zone::Exile);
    assert!(off_turn.state.resolving.is_none());
    assert!(!off_turn.state.land_played);
}

#[test]
fn revealed_library_spell_is_cast_from_library_and_pays_its_mandatory_cost() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &TOP_PLAY_OR_EXILE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let discard = put(&mut game, player, "Forest", Zone::Hand);
    let spell = put(&mut game, player, "Thrill of Possibility", Zone::Library);
    let card = spawn(&mut game, player, Card::Shock, Zone::Hand);
    cast(&mut game, card, None);
    game.state.players[player.index()].mana = [0; 6];
    pass_pair(&mut game);
    let object = game.object_ref(spell);
    let play = Action::CastRevealedDuringResolution {
        object,
        face: CastFace::Normal,
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == play)
        .unwrap();
    let revision = game.revision();
    let mut indexed = game.clone();
    indexed.apply_index(player, revision, index).unwrap();
    act(&mut game, play);
    assert_eq!(indexed.snapshot(), game.snapshot());
    for _ in 0..10 {
        if game.state.pending == Pending::Priority {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::PayCosts { .. }
                    | Action::BeginOrderedCosts
                    | Action::ChooseAdditionalCost { .. }
                    | Action::ChooseSpellCost { .. }
            )
        });
    }
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert!(game.state.resolving.is_none());
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(cast.method, CastMethod::Free);
    assert_eq!(cast.origin, Zone::Library);
    assert_eq!(cast.payment, [0; 6]);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
}

const TIMED_UNCAST_EXILE: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileUncastCreatureEntriesUntilCleanup],
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn resolved_entry_exile_outlives_its_sacrifice_but_expires_at_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &TIMED_UNCAST_EXILE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let caller = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let source = game.object_ref(caller);
    let counter = put(&mut game, opponent, "Tale's End", Zone::Hand);
    choose(
        &mut game,
        |action| matches!(action, Action::Activate { card, ability: 0, .. } if *card == caller),
    );
    assert_eq!(game.object_view(caller).zone, Zone::Graveyard);
    assert!(game.observe(player).uncast_creature_entry_exile.is_none());

    let mut countered = game.clone();
    let on_stack = Target::Stack(countered.state.stack.last().unwrap().id);
    act(&mut countered, Action::Pass);
    cast(&mut countered, counter, Some(on_stack));
    settle(&mut countered);
    assert!(
        countered
            .observe(player)
            .uncast_creature_entry_exile
            .is_none()
    );
    countered.move_object(caller, Zone::Battlefield);
    assert_eq!(countered.object_view(caller).zone, Zone::Battlefield);

    settle(&mut game);
    assert_eq!(
        game.observe(opponent).uncast_creature_entry_exile,
        Some(source)
    );
    for seat in [player, opponent] {
        let uncast = put(&mut game, seat, "Bear Cub", Zone::Graveyard);
        let arrival = game.move_object(uncast, Zone::Battlefield);
        assert_eq!(arrival.destination, Zone::Exile);
    }
    let cast_creature = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, cast_creature, None);
    settle(&mut game);
    assert_eq!(game.object_view(cast_creature).zone, Zone::Battlefield);
    let token_spell = put(&mut game, player, "Raise the Alarm", Zone::Hand);
    cast(&mut game, token_spell, None);
    settle(&mut game);
    assert_eq!(
        game.observe(player)
            .objects
            .iter()
            .filter(|object| object.is_token() && object.zone == Zone::Battlefield)
            .count(),
        2
    );

    game.finish_cleanup();
    assert!(game.observe(player).uncast_creature_entry_exile.is_none());
    game.move_object(caller, Zone::Battlefield);
    assert_eq!(game.object_view(caller).zone, Zone::Battlefield);
}

const OWN_PERMANENT: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 0,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const FOE_PERMANENT: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 0,
    relation: 1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const SACRIFICE_AND_REVEAL: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(OWN_PERMANENT),
            TargetSpec::one(FOE_PERMANENT),
        ]),
        program: &[Instruction::SacrificeTargetsThenRevealTopPermanent],
    }],
    ..CardRules::EMPTY
};
const SACRIFICE_PROTECTION: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentCausedDiscardAndSacrificeProhibited],
    }],
    ..CardRules::EMPTY
};

#[test]
fn only_players_who_actually_sacrifice_reveal_and_deploy_their_top_card() {
    let shield = Card::from_name("Omniscience").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &SACRIFICE_AND_REVEAL),
        (shield, &SACRIFICE_PROTECTION),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut base = scenario(player);
    let source = spawn(&mut base, player, Card::GrizzlyBears, Zone::Battlefield);
    let own = put(&mut base, player, "Forest", Zone::Library);
    let foe = put(&mut base, opponent, "Cancel", Zone::Library);
    base.state.step = Step::Attackers;
    base.state.pending = Pending::Attackers;

    let mut no_opponent_target = base.clone();
    act(&mut no_opponent_target, Action::Attack { card: source });
    act(&mut no_opponent_target, Action::FinishAttackers);
    assert!(no_opponent_target.state.stack.is_empty());
    assert_eq!(no_opponent_target.state.pending, Pending::Priority);

    let permanent = put(&mut base, opponent, "Mountain", Zone::Battlefield);
    act(&mut base, Action::Attack { card: source });
    act(&mut base, Action::FinishAttackers);
    reject(
        &mut base,
        Action::ChooseTarget {
            target: Target::Card(permanent),
        },
    );
    act(
        &mut base,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    act(
        &mut base,
        Action::ChooseTarget {
            target: Target::Card(permanent),
        },
    );

    let mut departed = base.clone();
    departed.move_object(permanent, Zone::Hand);
    let mut protected = base.clone();
    spawn(&mut protected, opponent, shield, Zone::Battlefield);
    let mut replaced = base.clone();
    put(&mut replaced, player, "Rest in Peace", Zone::Battlefield);

    let mut both_deploy = base.clone();
    let other_top = put(&mut both_deploy, opponent, "Plains", Zone::Library);
    settle(&mut both_deploy);
    assert_eq!(both_deploy.object_view(own).zone, Zone::Battlefield);
    assert_eq!(both_deploy.object_view(other_top).zone, Zone::Battlefield);

    for (mut game, sacrificed, destination) in [
        (base, true, Zone::Graveyard),
        (departed, false, Zone::Hand),
        (protected, false, Zone::Battlefield),
        (replaced, true, Zone::Exile),
    ] {
        settle(&mut game);
        assert_eq!(game.state.step, Step::Attackers);
        assert_eq!(game.object_view(own).zone, Zone::Battlefield);
        assert_eq!(game.object_view(permanent).zone, destination);
        assert_eq!(game.object_view(foe).zone, Zone::Library);
        assert_eq!(
            game.observe(player)
                .zone_reveals
                .iter()
                .any(|row| row.owner == opponent
                    && row.from == Zone::Library
                    && row.card.name() == "Cancel"),
            sacrificed
        );
    }
}

const DEPLOY_FACE_DOWN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DeployHandFaceDownArtifacts],
    ),
    ..CardRules::EMPTY
};

#[test]
fn hand_artifacts_enter_face_down_together_and_preserve_private_identities() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &DEPLOY_FACE_DOWN)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let deployment = spawn(&mut game, player, Card::Shock, Zone::Hand);
    let instant = put(&mut game, player, "Cancel", Zone::Hand);
    let land = put(&mut game, player, "Island", Zone::Hand);
    let kept = put(&mut game, player, "Bear Cub", Zone::Hand);
    let original_refs = [game.object_ref(instant), game.object_ref(land)];
    cast(&mut game, deployment, None);
    pass_pair(&mut game);

    let finish = Action::ChooseHandCard { object: None };
    let mut choose_none = game.clone();
    act(&mut choose_none, finish.clone());
    assert!(choose_none.observe(player).face_down_permanents.is_empty());
    for object in original_refs {
        let action = Action::ChooseHandCard {
            object: Some(object),
        };
        act(&mut game, action.clone());
        reject(&mut game, action);
        assert!(game.observe(opponent).hand_choice.is_none());
        assert!(game.observe(opponent).face_down_permanents.is_empty());
    }
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == finish)
        .unwrap();
    let revision = game.revision();
    let mut indexed = game.clone();
    indexed.apply_index(player, revision, index).unwrap();
    act(&mut game, finish);
    assert_eq!(game.snapshot(), indexed.snapshot());

    let private = game.observe(player).face_down_permanents;
    let public = game.observe(opponent).face_down_permanents;
    assert_eq!(private.len(), 2);
    assert_eq!(public.len(), 2);
    assert_eq!(game.object_view(kept).zone, Zone::Hand);
    for (row, visible) in private.iter().zip(&public) {
        let exact = row.object;
        assert!(
            !original_refs
                .iter()
                .any(|original| original.card == exact.card)
        );
        assert_eq!(row.cause, FaceDownCause::ArtifactCreature);
        assert_eq!(visible.object, exact);
        assert!(visible.underlying.is_none());
        let artifact = game.object_view(exact.card);
        assert_eq!(artifact.zone, Zone::Battlefield);
        assert_eq!(artifact.kinds, 17);
        assert_eq!(artifact.name, "");
        assert_eq!(stats(&game, exact.card), (5, 5));
        assert!(!game.legal_actions().iter().any(|action| {
            matches!(action, Action::BeginFaceUp { object, .. } if *object == exact)
        }));
    }
    let concealed_instant = private
        .iter()
        .find(|row| row.underlying.is_some_and(|card| card.name() == "Cancel"))
        .unwrap()
        .object;
    let copy = put(&mut game, player, "Quasiduplicate", Zone::Hand);
    cast(&mut game, copy, Some(Target::Card(concealed_instant.card)));
    settle(&mut game);
    let token = game
        .observe(opponent)
        .objects
        .into_iter()
        .find(|row| row.is_token())
        .unwrap();
    assert_eq!(token.kinds, 17);
    assert_eq!(stats(&game, token.id), (5, 5));
    assert!(!game.is_face_down(token.reference));

    game.move_object(concealed_instant.card, Zone::Graveyard);
    let revealed = game
        .observe(opponent)
        .objects
        .into_iter()
        .find(|row| row.id == concealed_instant.card)
        .unwrap();
    assert_eq!(revealed.zone, Zone::Graveyard);
    assert_eq!(revealed.card.name(), "Cancel");
    assert!(!game.is_face_down(revealed.reference));
}

const COPY_AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: 0,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CopyCreatureForAttachment),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const COPY_DONOR: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::HEXPROOF,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};

const MOVE_COPY_AURA: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(object(32)),
            TargetSpec::one(TargetRule::Creature),
        ]),
        &[Instruction::MayMoveAttachmentByGroups {
            attachment: 0,
            recipient: 1,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn attachment_copy_freezes_untargeted_creature_values_and_follows_the_aura() {
    let aura_card = Card::from_name("Combat Research").unwrap();
    let _rules = fixture_rules::activate(&[
        (aura_card, &COPY_AURA),
        (Card::HillGiant, &COPY_DONOR),
        (Card::Shock, &MOVE_COPY_AURA),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let donor = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    let aura = spawn(&mut game, player, aura_card, Zone::Hand);
    game.state.objects[donor as usize].growth = Stats {
        power: 5,
        toughness: 5,
    };
    cast(&mut game, aura, Some(Target::Card(first)));
    pass_pair(&mut game);

    let select = |object| Action::ChooseEntryValue {
        value: EntryChoiceValue::Object(object),
    };
    let first_ref = game.object_ref(first);
    let donor_ref = game.object_ref(donor);
    let forest_ref = game.object_ref(forest);
    reject(&mut game, select(forest_ref));
    reject(
        &mut game,
        select(ObjectRef {
            generation: donor_ref.generation + 1,
            ..donor_ref
        }),
    );
    let mut choose_self = game.clone();
    act(&mut choose_self, select(first_ref));
    assert_eq!(stats(&choose_self, first), (2, 2));

    let choose_donor = select(donor_ref);
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choose_donor)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, choose_donor);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_ref(first), first_ref);
    assert_eq!(game.object_view(aura).attached_to, Some(first_ref));
    assert!(game.keywords(first).contains(Keywords::HEXPROOF));
    assert_eq!(stats(&game, donor), (8, 9));
    assert_eq!(stats(&game, first), (3, 4));

    game.move_object(donor, Zone::Exile);
    assert_eq!(stats(&game, first), (3, 4));

    let mut phased = game.clone();
    let copy = phased.temporary_copy_view(first_ref).unwrap();
    phased.phase_out_batch(&[aura]);
    assert_eq!(phased.object_view(aura).zone, Zone::PhasedOut);
    assert_eq!(stats(&phased, first), (2, 2));
    phased.apply_temporary_copy(
        first_ref,
        CopyRecipe::new(Card::GrizzlyBears),
        CopyDeadline::EndOfTurn,
    );
    phased.phase_in_for_untap(player);
    assert_eq!(phased.object_view(aura).zone, Zone::Battlefield);
    assert_eq!(stats(&phased, first), (2, 2));
    assert_eq!(
        phased
            .temporary_copy_view(first_ref)
            .unwrap()
            .layers
            .first(),
        copy.layers.first()
    );
    phased.expire_temporary_copies(true);
    assert_eq!(stats(&phased, first), (3, 4));
    phased.phase_out_batch(&[first]);
    assert_eq!(phased.object_view(aura).zone, Zone::PhasedOut);
    phased.phase_in_for_untap(player);
    assert_eq!(phased.object_ref(first), first_ref);
    assert_eq!(phased.object_view(aura).attached_to, Some(first_ref));
    assert_eq!(phased.temporary_copy_view(first_ref).unwrap(), copy);

    let movement = spawn(&mut game, player, Card::Shock, Zone::Hand);
    announce(
        &mut game,
        movement,
        &[Target::Card(aura), Target::Card(second)],
    );
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(second))
    );
    assert_eq!(stats(&game, first), (2, 2));
    assert_eq!(stats(&game, second), (3, 4));

    let mut death = game.clone();
    let murder = put(&mut death, player, "Murder", Zone::Hand);
    cast(&mut death, murder, Some(Target::Card(second)));
    settle(&mut death);
    assert_eq!(death.state.players[player.index()].life, 23);

    game.move_object(aura, Zone::Graveyard);
    assert_eq!(stats(&game, second), (2, 2));
    assert!(!game.keywords(second).contains(Keywords::HEXPROOF));
}

#[test]
fn private_artifact_entry_obscures_every_known_candidate_only_if_one_enters() {
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &DEPLOY_FACE_DOWN),
        (Card::GrizzlyBears, &TIMED_UNCAST_EXILE),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let deployment = spawn(&mut game, player, Card::Shock, Zone::Hand);
        let instant = put(&mut game, player, "Cancel", Zone::Hand);
        let land = put(&mut game, player, "Island", Zone::Hand);
        let other = put(&mut game, opponent, "Bear Cub", Zone::Hand);
        let candidates = [game.object_ref(instant), game.object_ref(land)];
        let other = game.object_ref(other);
        game.state
            .known_hand
            .extend([candidates[0], other, candidates[1]]);
        let mut redirected = game.clone();
        let caller = spawn(
            &mut redirected,
            player,
            Card::GrizzlyBears,
            Zone::Battlefield,
        );
        choose(
            &mut redirected,
            |action| matches!(action, Action::Activate { card, ability: 0, .. } if *card == caller),
        );
        settle(&mut redirected);
        cast(&mut redirected, deployment, None);
        pass_pair(&mut redirected);
        act(
            &mut redirected,
            Action::ChooseHandCard {
                object: Some(candidates[0]),
            },
        );
        act(&mut redirected, Action::ChooseHandCard { object: None });
        let public = redirected.observe(opponent);
        assert_eq!(public.known_hand, [other, candidates[1]]);
        assert!(public.face_down_permanents.is_empty());
        assert!(
            public
                .objects
                .iter()
                .any(|row| row.zone == Zone::Exile && row.name == "Cancel")
        );

        cast(&mut game, deployment, None);
        pass_pair(&mut game);
        let original = game.snapshot();

        let finish = Action::ChooseHandCard { object: None };
        let mut zero = game.clone();
        act(&mut zero, finish.clone());
        assert_eq!(
            zero.observe(opponent).known_hand,
            [candidates[0], other, candidates[1]]
        );
        assert!(zero.observe(opponent).face_down_permanents.is_empty());

        let mut results = Vec::new();
        for selected in candidates {
            game.restore(&original).unwrap();
            act(
                &mut game,
                Action::ChooseHandCard {
                    object: Some(selected),
                },
            );
            assert_eq!(
                game.observe(opponent).known_hand,
                [candidates[0], other, candidates[1]]
            );
            act(&mut game, finish.clone());
            let mut public = game.observe(opponent);
            assert_eq!(public.known_hand, [other]);
            assert!(
                !public
                    .objects
                    .iter()
                    .any(|row| candidates.contains(&row.reference))
            );
            let [artifact] = public.face_down_permanents.as_slice() else {
                panic!("one exact face-down artifact should be public");
            };
            assert_eq!(artifact.cause, FaceDownCause::ArtifactCreature);
            assert!(artifact.underlying.is_none());
            let own = game.observe(player);
            assert_eq!(
                own.face_down_permanents[0].underlying,
                Some(if selected == candidates[0] {
                    Card::from_name("Cancel").unwrap()
                } else {
                    Card::Island
                })
            );
            public.revision = 0;
            results.push(serde_json::to_value(public).unwrap());
        }
        assert_eq!(results[0], results[1]);
    }
}

#[test]
fn priest_and_resolved_uncast_creature_exile_share_one_replacement_until_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &TIMED_UNCAST_EXILE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let priest = put(&mut game, player, "Containment Priest", Zone::Hand);
    cast(&mut game, priest, None);
    settle(&mut game);
    let priest = game.object_ref(priest);
    let caller = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let timed = game.object_ref(caller);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    choose(
        &mut game,
        |action| matches!(action, Action::Activate { card, ability: 0, .. } if *card == caller),
    );
    settle(&mut game);

    for source in [timed, priest] {
        assert_eq!(
            game.observe(player).uncast_creature_entry_exile,
            (source == timed).then_some(timed)
        );
        let creature = put(&mut game, player, "Famished Worldsire", Zone::Graveyard);
        let exact = game.object_ref(creature);
        game.stage_entries(
            vec![game.entry_move(creature, Zone::Battlefield, false)],
            None,
        );
        assert!(game.advance_entries());
        let order = game.observe(player).entry_replacement_order.unwrap();
        assert_eq!(order.entrant, exact);
        assert_eq!(
            order
                .effects
                .iter()
                .filter(|effect| !effect.intrinsic)
                .count(),
            1
        );
        assert!(order.effects.iter().any(|effect| {
            effect.intrinsic && effect.kind == EntryReplacementEffectKind::Devour
        }));
        act(
            &mut game,
            Action::ChooseEntryReplacement {
                source,
                intrinsic: false,
            },
        );
        assert_eq!(game.object_view(creature).zone, Zone::Exile);
        assert_eq!(game.object_view(land).zone, Zone::Battlefield);
        assert_eq!(game.object_view(priest.card).zone, Zone::Battlefield);
        game.finish_cleanup();
    }
    game.move_object(priest.card, Zone::Exile);
    let creature = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    assert_eq!(
        game.move_object(creature, Zone::Battlefield).destination,
        Zone::Battlefield
    );
}

#[test]
fn raw_attachment_copy_proposals_use_the_exact_donor_without_visiting_the_cohort() {
    let aura_card = Card::from_name("Combat Research").unwrap();
    let _rules = fixture_rules::activate(&[(aura_card, &COPY_AURA)]);
    let player = Player::P0;
    let mut allowance = None;
    for count in [0, 128] {
        let mut game = scenario(player);
        let host = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        for _ in 0..count {
            put(
                &mut game,
                player.other(),
                "Grizzly Bears",
                Zone::Battlefield,
            );
        }
        let donor = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let aura = spawn(&mut game, player, aura_card, Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(host)));
        pass_pair(&mut game);
        assert_eq!(game.decision_kind(), Some(DecisionKind::EntryValue));
        let donor = game.object_ref(donor);
        let action = Action::ChooseEntryValue {
            value: EntryChoiceValue::Object(donor),
        };
        assert_eq!(
            game.legal_actions()
                .iter()
                .filter(|action| { matches!(action, Action::ChooseEntryValue { .. }) })
                .count(),
            count + 2
        );
        let probe = |budget, proposal: &Action| {
            Game::limit_next_legality_check(budget);
            game.check_work(|| {
                game.visit_requested_actions(Some(proposal), |action| action == *proposal)
            })
        };

        if let Some(limit) = allowance {
            assert_eq!(probe(limit, &action), Some(true));
            let stale = Action::ChooseEntryValue {
                value: EntryChoiceValue::Object(ObjectRef {
                    generation: donor.generation + 1,
                    ..donor
                }),
            };
            assert_eq!(probe(limit, &stale), Some(false));
        } else {
            let limit = (0..=256)
                .find(|&budget| probe(budget, &action) == Some(true))
                .unwrap();
            allowance = Some(limit + 8);
        }
    }
}
