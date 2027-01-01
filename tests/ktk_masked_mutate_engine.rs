//! A token's creation recipe, its merged abilities and its face-down mask are distinct.
use crate::support::*;
use rustmage_core::{
    cards::authored::{CardExtras, CardRules},
    cards::*,
    engine::*,
};

const HOST: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    extras: &CardExtras {
        reveal_morph: Some(ChoiceColor::Green),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const P: Player = Player::P0;

fn merge(on_top: bool) -> (Game, ObjectRef, CardId, CopyRecipe) {
    let mut game = scenario(P);
    let mut base = CopyRecipe::new(Card::GrizzlyBears);
    base.overrides = Some(CopyOverrides {
        name: Some("Forest Guardian"),
        keywords: Keywords::VIGILANCE,
        ..CopyOverrides::NONE
    });
    let id = game.state.objects.len() as CardId;
    game.stage_copy_creation(P, base, 1);
    game.advance_replacements(true);
    game.advance_entries();
    let host = game.object_ref(id);
    game.turn_permanent_face_down(host);
    let donor = put(&mut game, P, "Dreamtail Heron", Zone::Hand);
    mutate(&mut game, host, donor, 3, on_top);
    assert_eq!(game.object_ref(id), host);
    assert_eq!(game.mutation_count(host), 1);
    assert_eq!(game.is_face_down(host), !on_top);
    (game, host, donor, base)
}

fn mutate(game: &mut Game, host: ObjectRef, donor: CardId, generic: u32, on_top: bool) {
    act(
        game,
        Action::AnnounceMutate {
            card: donor,
            face: CastFace::Normal,
            cost: ManaCost::with_symbols(generic, &[ChoiceColor::Blue]),
            origin: PaidCastOrigin::Ordinary,
            flash_surcharge: false,
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(host.card),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
    act(game, Action::Pass);
    act(game, Action::Pass);
    act(game, Action::ChooseMutationPlacement { on_top });
    settle(game);
}

#[test]
fn turning_up_a_mutated_copy_token_preserves_its_name_and_the_lower_components_flying() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HOST)]);
    let (mut game, host, _, _) = merge(false);
    let public = game.try_observe(P.other()).unwrap();
    let masked = public.objects.iter().find(|o| o.reference == host).unwrap();
    assert!(masked.is_token() && masked.copy_recipe.is_none());
    assert_eq!((masked.name, masked.power, masked.toughness), ("", 2, 2));
    assert!(!masked.keywords.contains(Keywords::FLYING));
    assert!(!masked.keywords.contains(Keywords::VIGILANCE));
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
    let green = put(&mut game, P, "Llanowar Elves", Zone::Hand);
    let action = Action::TurnFaceUpRevealing {
        object: host,
        reveal: game.object_ref(green),
    };
    let at = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(P, indexed.revision(), at).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    let visible = game.object_view(host.card);
    assert_eq!(visible.reference, host);
    assert!(visible.is_token() && visible.keywords.contains(Keywords::FLYING));
    assert!(visible.keywords.contains(Keywords::VIGILANCE));
    assert_eq!(
        (visible.name, visible.power, visible.toughness),
        ("Forest Guardian", 3, 1)
    );
    assert!(
        game.try_observe(P.other()).unwrap().merged_permanents[0]
            .components
            .iter()
            .all(|part| !part.face_down)
    );
}

#[test]
fn a_new_top_unmasks_the_lower_mutator_but_not_the_face_down_tokens_abilities() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HOST)]);
    let (mut game, host, _, _) = merge(false);
    let donor = put(&mut game, P, "Sea-Dasher Octopus", Zone::Hand);
    mutate(&mut game, host, donor, 1, true);
    assert_eq!(game.mutation_count(host), 2);
    assert!(!game.is_face_down(host));
    let visible = game.object_view(host.card);
    assert_eq!(visible.name, "Sea-Dasher Octopus");
    assert!(visible.keywords.contains(Keywords::FLYING));
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert!(!visible.keywords.contains(Keywords::VIGILANCE));
}

#[test]
fn turning_the_whole_merge_up_restores_the_previously_concealed_tokens_abilities() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HOST)]);
    let (mut game, host, _, _) = merge(true);
    let before = game.object_view(host.card);
    assert_eq!(before.name, "Dreamtail Heron");
    assert!(!before.keywords.contains(Keywords::VIGILANCE));
    game.turn_permanent_face_down(host);
    assert!(game.is_face_down(host));
    let mut special = game.clone();
    assert!(game.turn_manifest_face_up(host, P));
    let visible = game.object_view(host.card);
    assert_eq!(visible.reference, host);
    assert_eq!(
        (visible.name, visible.power, visible.toughness),
        ("Dreamtail Heron", 3, 4)
    );
    assert!(visible.keywords.contains(Keywords::FLYING));
    assert!(visible.keywords.contains(Keywords::VIGILANCE));
    assert!(
        game.try_observe(P.other()).unwrap().merged_permanents[0]
            .components
            .iter()
            .all(|part| !part.face_down)
    );
    let green = put(&mut special, P, "Llanowar Elves", Zone::Hand);
    let action = Action::TurnFaceUpRevealing {
        object: host,
        reveal: special.object_ref(green),
    };
    assert!(special.legal_actions().contains(&action));
    act(&mut special, action);
    assert_eq!(special.copy_recipe(host), game.copy_recipe(host));
    assert!(
        special
            .try_observe(P.other())
            .unwrap()
            .known_hand
            .contains(&special.object_ref(green))
    );
}

#[test]
fn a_copy_applied_after_the_covering_mutation_survives_turn_up_until_expiry() {
    use rustmage_core::engine::temporary_copy::CopyDeadline;

    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HOST)]);
    let (mut game, host, _, _) = merge(true);
    game.apply_temporary_copy(
        host,
        CopyRecipe::new(Card::HillGiant),
        CopyDeadline::EndOfTurn,
    );
    game.turn_permanent_face_down(host);
    assert!(game.turn_manifest_face_up(host, P));
    let copied = game.object_view(host.card);
    assert_eq!(copied.name, "Hill Giant");
    assert!(!copied.keywords.contains(Keywords::FLYING));
    assert!(!copied.keywords.contains(Keywords::VIGILANCE));
    assert!(game.expire_temporary_copies(true));
    let restored = game.object_view(host.card);
    assert_eq!(restored.name, "Dreamtail Heron");
    assert!(restored.keywords.contains(Keywords::FLYING));
    assert!(restored.keywords.contains(Keywords::VIGILANCE));
}

#[test]
fn copy_expiry_under_a_new_top_retains_only_the_face_up_mutators_abilities() {
    use rustmage_core::engine::temporary_copy::CopyDeadline;

    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HOST)]);
    let (mut game, host, _, _) = merge(false);
    game.apply_temporary_copy(
        host,
        CopyRecipe::new(Card::HillGiant),
        CopyDeadline::EndOfTurn,
    );
    let donor = put(&mut game, P, "Sea-Dasher Octopus", Zone::Hand);
    mutate(&mut game, host, donor, 1, true);
    let check = |game: &Game| {
        let visible = game.object_view(host.card);
        assert_eq!(visible.name, "Sea-Dasher Octopus");
        assert!(visible.keywords.contains(Keywords::FLYING));
        assert!(!visible.keywords.contains(Keywords::VIGILANCE));
    };
    check(&game);
    assert!(game.expire_temporary_copies(true));
    check(&game);
}

#[test]
fn earlier_copy_layers_do_not_uncover_a_fixed_token_beneath_a_mutator() {
    use rustmage_core::engine::temporary_copy::CopyDeadline;

    let mut game = scenario(P);
    let soldier = Card::from_name("@token/bro-soldier").unwrap();
    let id = game.state.objects.len() as CardId;
    game.create_tokens(P, soldier, 1, false);
    let host = game.object_ref(id);
    game.apply_temporary_copy(
        host,
        CopyRecipe::new(Card::from_name("Serra Angel").unwrap()),
        CopyDeadline::EndOfTurn,
    );
    game.apply_temporary_copy(
        host,
        CopyRecipe::new(Card::HillGiant),
        CopyDeadline::NextEndStep,
    );
    game.turn_permanent_face_down(host);
    let masked = game.object_view(id).card;
    let donor = put(&mut game, P, "Sea-Dasher Octopus", Zone::Hand);
    mutate(&mut game, host, donor, 1, true);
    let check = |game: &Game| {
        let visible = game.object_view(id);
        assert_eq!(visible.name, "Sea-Dasher Octopus");
        assert!(!visible.keywords.contains(Keywords::VIGILANCE));
        assert_eq!(game.state.objects[id as usize].card, masked);
    };
    game.expire_next_end_step_copies();
    check(&game);
    let mut revealed = game.clone();
    revealed.turn_permanent_face_down(host);
    assert!(revealed.turn_manifest_face_up(host, P));
    let visible = revealed.object_view(id);
    assert_eq!(visible.name, "Sea-Dasher Octopus");
    assert!(visible.keywords.contains(Keywords::VIGILANCE));
    assert!(visible.keywords.contains(Keywords::FLYING));
    assert!(revealed.expire_temporary_copies(true));
    let expired = revealed.object_view(id);
    assert_eq!(expired.name, "Sea-Dasher Octopus");
    assert!(!expired.keywords.contains(Keywords::VIGILANCE));
    assert!(!expired.keywords.contains(Keywords::FLYING));
    assert!(game.expire_temporary_copies(true));
    check(&game);
    game.move_object(id, Zone::Graveyard);
    let token = game.object_view(id);
    assert_eq!((token.zone, token.card), (Zone::Graveyard, soldier));
    assert!(token.is_token() && token.copy_recipe.is_none());
}

#[test]
fn a_concealed_fixed_token_splits_without_acquiring_a_copy_recipe() {
    let soldier = Card::from_name("@token/bro-soldier").unwrap();
    for top in [false, true] {
        let mut game = scenario(P);
        let id = game.state.objects.len() as CardId;
        game.create_tokens(P, soldier, 1, false);
        let host = game.object_ref(id);
        game.turn_permanent_face_down(host);
        let donor = put(&mut game, P, "Dreamtail Heron", Zone::Hand);
        mutate(&mut game, host, donor, 3, top);
        if top {
            game.turn_permanent_face_down(host);
        }
        let event = game.move_object(id, Zone::Graveyard);
        assert_eq!(event.before.is_token(), !top);
        let token = game.object_view(id);
        assert_eq!((token.zone, token.card), (Zone::Graveyard, soldier));
        assert!(token.is_token() && token.copy_recipe.is_none());
        assert_eq!(game.state.objects[id as usize].copy_kind, CopyKind::None);
        assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    }
}

#[test]
fn a_concealed_copy_token_keeps_only_its_creation_recipe_when_the_components_split() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HOST)]);
    for top in [false, true] {
        let (mut game, host, donor, original) = merge(top);
        let event = game.move_object(host.card, Zone::Graveyard);
        assert_eq!(event.before.is_token(), !top);
        assert_eq!(event.before.keywords.contains(Keywords::FLYING), top);
        let token = game.object_view(host.card);
        assert!(token.is_token());
        assert_eq!(token.zone, Zone::Graveyard);
        assert_eq!(token.copy_recipe, Some(original));
        assert!(!token.keywords.contains(Keywords::FLYING));
        let card = game.object_view(donor);
        assert_eq!(card.zone, Zone::Graveyard);
        assert!(!card.is_token());
    }
}

#[test]
fn projected_second_concealment_splits_the_original_token_and_its_creation_recipe() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HOST)]);
    let (mut game, host, _, base) = merge(true);
    game.turn_permanent_face_down(host);
    crate::ktk_masked_payment_engine::compare_sacrifice(
        &game,
        host,
        Card::GrizzlyBears,
        Some(base),
    );
}
