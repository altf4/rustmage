//! Core Set 2019 blue and multicolor activations, artifacts, and linked faces.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const O: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn play(game: &mut Game, name: &str) -> CardId {
    let id = put(game, P, name, Zone::Hand);
    cast(game, id, None);
    settle(game);
    id
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>, costs: &[CardId]) {
    activate_paying_counters(game, card, ability, target, costs, Counters::default());
}

fn activate_paying_counters(
    game: &mut Game,
    card: CardId,
    ability: u16,
    target: Option<Target>,
    costs: &[CardId],
    counter_payment: Counters,
) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment,
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    for _ in 0..12 {
        if game.state.announcing.is_none() {
            return;
        }
        choose(game, |action| match action {
            Action::ChooseAdditionalCost { object } => costs.contains(&object.card),
            Action::Discard { card } => costs.contains(card),
            Action::BeginOrderedCosts
            | Action::ChooseActivationCost { .. }
            | Action::FinishAdditionalCostGroup
            | Action::FinishTargets
            | Action::PayCosts { .. } => true,
            _ => false,
        });
    }
    panic!("activation payment did not finish");
}

fn attack(game: &mut Game, card: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

fn step(game: &mut Game, step: Step) {
    game.begin_step(step);
    game.give_priority();
    game.prepare_triggers();
}

fn tokens(game: &Game) -> Vec<ObjectView> {
    game.observe(P)
        .objects
        .into_iter()
        .filter(|o| o.zone == Zone::Battlefield && o.controller == P && o.is_token())
        .collect()
}

#[test]
fn artifact_thresholds_drive_static_bonuses_and_actual_draws() {
    let mut game = scenario(P);
    let engineer = play(&mut game, "Aerial Engineer");
    let prodigy = play(&mut game, "Gearsmith Prodigy");
    put(&mut game, O, "Darksteel Colossus", Zone::Battlefield);
    assert_eq!(stats(&game, engineer), (2, 4));
    assert_eq!(stats(&game, prodigy), (1, 2));
    assert!(!game.keywords(engineer).contains(Keywords::FLYING));
    play(&mut game, "Scholar of Stars");
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);

    let first = put(&mut game, P, "Tormod's Crypt", Zone::Battlefield);
    let second = put(&mut game, P, "Arcane Signet", Zone::Battlefield);
    assert_eq!(stats(&game, engineer), (4, 4));
    assert_eq!(stats(&game, prodigy), (2, 2));
    assert!(game.keywords(engineer).contains(Keywords::FLYING));
    let scholar = put(&mut game, P, "Scholar of Stars", Zone::Hand);
    cast(&mut game, scholar, None);
    passes(&mut game);
    let mut lost = game.clone();
    lost.move_object(first, Zone::Graveyard);
    lost.move_object(second, Zone::Graveyard);
    settle(&mut lost);
    assert_eq!(lost.state.players[P.index()].cards_drawn_this_turn, 0);
    assert_eq!(stats(&lost, engineer), (2, 4));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);

    play(&mut game, "One with the Machine");
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 3);
}

#[test]
fn brawl_bash_ogre_sacrifices_another_creature_only_if_chosen() {
    let mut game = scenario(P);
    let ogre = put(&mut game, P, "Brawl-Bash Ogre", Zone::Battlefield);
    let food = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    assert!(game.keywords(ogre).contains(Keywords::MENACE));
    attack(&mut game, ogre);
    passes(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    assert_eq!(stats(&declined, ogre), (3, 3));
    for excluded in [ogre, foe] {
        let object = game.object_ref(excluded);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    let object = game.object_ref(food);
    choose(
        &mut game,
        |a| matches!(a, Action::ChooseAdditionalCost { object: pick } if *pick == object),
    );
    choose(&mut game, |a| matches!(a, Action::PayResolutionMana { .. }));
    assert_eq!(game.object_view(food).zone, Zone::Graveyard);
    assert_eq!(stats(&game, ogre), (5, 5));
}

#[test]
fn chromium_pays_a_discard_to_change_form_without_losing_its_evasion() {
    let mut game = scenario(O);
    let dragon = put(&mut game, P, "Chromium, the Mutable", Zone::Hand);
    let counter = put(&mut game, O, "Cancel", Zone::Hand);
    let discard = put(&mut game, P, "Island", Zone::Hand);
    let blocker = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    act(&mut game, Action::Pass);
    cast(&mut game, dragon, None);
    let spell = game.state.stack.last().unwrap().source.unwrap().id;
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(spell)));
    settle(&mut game);
    assert_eq!(game.object_view(dragon).zone, Zone::Battlefield);
    assert_eq!(stats(&game, dragon), (7, 7));
    assert!(game.keywords(dragon).contains(Keywords::FLYING));
    game.state.active = P;
    game.give_priority();
    game.add_counter(dragon, CounterKind::PlusOne, 1);
    let mut empty = game.clone();
    empty.move_object(discard, Zone::Exile);
    reject(
        &mut empty,
        Action::AnnounceActivate {
            card: dragon,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    activate(&mut game, dragon, 0, None, &[discard]);
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(stats(&game, dragon), (2, 2));
    assert!(game.object_view(dragon).has_subtype("Human"));
    assert!(game.keywords(dragon).contains(Keywords::HEXPROOF));
    assert!(!game.keywords(dragon).contains(Keywords::FLYING));
    assert!(!game.can_block_pair(blocker, dragon));
    game.finish_cleanup();
    assert_eq!(stats(&game, dragon), (8, 8));
    assert!(game.object_view(dragon).has_subtype("Dragon"));
}

#[test]
fn deckhand_distinguishes_targeting_spells_and_spirit_blockers() {
    let mut game = scenario(P);
    let deckhand = play(&mut game, "Departed Deckhand");
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let spirit = put(&mut game, O, "Supreme Phantom", Zone::Battlefield);
    let nonspirit = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    assert!(game.can_block_pair(spirit, deckhand));
    assert!(!game.can_block_pair(nonspirit, deckhand));
    activate(&mut game, deckhand, 0, Some(Target::Card(ally)), &[]);
    settle(&mut game);
    assert!(game.can_block_pair(spirit, ally));
    assert!(!game.can_block_pair(nonspirit, ally));
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(deckhand)));
    assert_eq!(game.state.stack.len(), 2);
    passes(&mut game);
    assert_eq!(game.object_view(deckhand).zone, Zone::Graveyard);
    settle(&mut game);
}

#[test]
fn djinn_uses_an_exact_wish_for_the_revealed_card_or_its_exile() {
    let mut game = scenario(P);
    let djinn = play(&mut game, "Djinn of Wishes");
    let land = put(&mut game, P, "Watery Grave", Zone::Library);
    assert_eq!(game.counter_count(djinn, CounterKind::Wish), 3);
    assert!(game.keywords(djinn).contains(Keywords::FLYING));
    activate_paying_counters(
        &mut game,
        djinn,
        0,
        None,
        &[],
        Counters::of(CounterKind::Wish, 1),
    );
    assert_eq!(game.counter_count(djinn, CounterKind::Wish), 2);
    passes(&mut game);
    assert!(game.observe(O).library_cast_look.unwrap().public);
    let mut declined = game.clone();
    act(&mut declined, Action::FinishResolutionCasts);
    assert_eq!(declined.object_view(land).zone, Zone::Exile);
    act(&mut game, Action::PlayLand { card: land });
    act(&mut game, Action::ChooseEntryLife { pay: false });
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert!(game.object_view(land).tapped);
    assert!(game.state.resolving.is_none());
}

#[test]
fn disciple_has_five_mana_outputs_and_pays_its_dragon_cost() {
    let mut game = scenario(P);
    let disciple = put(&mut game, P, "Draconic Disciple", Zone::Battlefield);
    for color in 0..5 {
        let mut fork = game.clone();
        let mut expected = [0; 6];
        expected[color] = 1;
        choose(
            &mut fork,
            |a| matches!(a, Action::ActivateMana { card, ability: 0, production, .. } if *card == disciple && *production == expected),
        );
        assert_eq!(fork.state.players[P.index()].mana[color], 9);
        assert!(fork.object_view(disciple).tapped);
    }
    activate(&mut game, disciple, 1, None, &[]);
    assert_eq!(game.object_view(disciple).zone, Zone::Graveyard);
    settle(&mut game);
    let dragon = &tokens(&game)[0];
    assert!(dragon.has_subtype("Dragon"));
    assert!(dragon.keywords.contains(Keywords::FLYING));
    assert_eq!(stats(&game, dragon.id), (5, 5));
    assert_eq!(dragon.colors, 8);
}

#[test]
fn nexus_queues_an_extra_turn_and_reveals_when_shuffled_from_anywhere() {
    let mut game = scenario(P);
    let nexus = put(&mut game, P, "Nexus of Fate", Zone::Hand);
    let mut discarded = game.clone();
    discarded.move_object(nexus, Zone::Graveyard);
    assert_eq!(discarded.object_view(nexus).zone, Zone::Library);
    cast(&mut game, nexus, None);
    settle(&mut game);
    assert_eq!(game.object_view(nexus).zone, Zone::Library);
    assert!(
        game.observe(O)
            .zone_reveals
            .iter()
            .any(|row| row.card.name() == "Nexus of Fate")
    );
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert_eq!(game.state.active, P);
}

#[test]
fn palladia_mors_loses_hexproof_only_after_actual_damage() {
    let mut game = scenario(P);
    let dragon = put(&mut game, P, "Palladia-Mors, the Ruiner", Zone::Battlefield);
    assert!(
        game.keywords(dragon).contains(
            Keywords::FLYING
                .union(Keywords::VIGILANCE)
                .union(Keywords::TRAMPLE)
                .union(Keywords::HEXPROOF)
        )
    );
    attack(&mut game, dragon);
    assert!(!game.object_view(dragon).tapped);
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    assert_eq!(game.observe(O).players[O.index()].life, 14);
    assert!(!game.keywords(dragon).contains(Keywords::HEXPROOF));
    game.move_object(dragon, Zone::Exile);
    game.move_object(dragon, Zone::Battlefield);
    assert!(game.keywords(dragon).contains(Keywords::HEXPROOF));
}

#[test]
fn sai_and_satyr_check_cast_types_and_sai_pays_two_artifacts() {
    let mut game = scenario(P);
    let sai = play(&mut game, "Sai, Master Thopterist");
    play(&mut game, "Satyr Enchanter");
    assert!(tokens(&game).is_empty());
    let crypt = play(&mut game, "Tormod's Crypt");
    assert_eq!(tokens(&game).len(), 1);
    let thopter = tokens(&game)[0].id;
    assert_eq!(tokens(&game)[0].kinds, 17);
    assert!(game.keywords(thopter).contains(Keywords::FLYING));
    play(&mut game, "Psychic Corrosion");
    assert_eq!(tokens(&game).len(), 1);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    activate(&mut game, sai, 0, None, &[crypt, thopter]);
    assert_eq!(game.object_view(crypt).zone, Zone::Graveyard);
    assert!(tokens(&game).is_empty());
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
}

#[test]
fn salvager_returns_the_exact_own_instant_or_sorcery_card() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Cancel", Zone::Graveyard);
    let foreign = put(&mut game, O, "Cancel", Zone::Graveyard);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let salvager = put(&mut game, P, "Salvager of Secrets", Zone::Hand);
    cast(&mut game, salvager, None);
    passes(&mut game);
    for id in [foreign, creature] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(spell),
        },
    );
    let mut departed = game.clone();
    departed.move_object(spell, Zone::Exile);
    departed.move_object(spell, Zone::Graveyard);
    settle(&mut departed);
    assert_eq!(departed.object_view(spell).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
}

#[test]
fn skilled_animator_continuously_animates_its_exact_artifact() {
    let mut game = scenario(P);
    let artifact = put(&mut game, P, "Arcane Signet", Zone::Battlefield);
    let other = put(&mut game, O, "Arcane Signet", Zone::Battlefield);
    let animator = put(&mut game, P, "Skilled Animator", Zone::Hand);
    cast(&mut game, animator, None);
    passes(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(artifact),
        },
    );
    let mut departed = game.clone();
    departed.move_object(animator, Zone::Graveyard);
    settle(&mut departed);
    assert_eq!(departed.object_view(artifact).kinds, 16);
    settle(&mut game);
    assert_eq!(game.object_view(artifact).kinds, 17);
    assert_eq!(stats(&game, artifact), (5, 5));
    game.add_counter(artifact, CounterKind::PlusOne, 1);
    assert_eq!(stats(&game, artifact), (6, 6));
    game.move_object(animator, Zone::Graveyard);
    assert_eq!(game.object_view(artifact).kinds, 16);
}

#[test]
fn patrol_pays_before_it_targets_another_creature() {
    let mut game = scenario(P);
    let patrol = put(&mut game, P, "Skyrider Patrol", Zone::Battlefield);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    assert!(game.keywords(patrol).contains(Keywords::FLYING));
    step(&mut game, Step::BeginCombat);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    passes(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    assert_eq!(declined.counter_count(ally, CounterKind::PlusOne), 0);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 1, 0, 0, 1, 0],
        },
    );
    for id in [patrol, other] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 0);
    settle(&mut game);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
    assert!(game.keywords(ally).contains(Keywords::FLYING));
    game.finish_cleanup();
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
    assert!(!game.keywords(ally).contains(Keywords::FLYING));
}

#[test]
fn supreme_phantom_buffs_other_controlled_spirits_only() {
    let mut game = scenario(P);
    let opponent = put(&mut game, O, "Spectral Sailor", Zone::Battlefield);
    let yours = put(&mut game, P, "Spectral Sailor", Zone::Battlefield);
    let other = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let first = play(&mut game, "Supreme Phantom");
    assert_eq!(stats(&game, first), (1, 3));
    assert_eq!(stats(&game, yours), (2, 2));
    assert_eq!(stats(&game, opponent), (1, 1));
    assert_eq!(stats(&game, other), (2, 2));
    let second = play(&mut game, "Supreme Phantom");
    assert_eq!(stats(&game, first), (2, 4));
    assert_eq!(stats(&game, second), (2, 4));
    game.move_object(first, Zone::Graveyard);
    assert_eq!(stats(&game, second), (1, 3));
}

#[test]
fn surge_mare_checks_green_blockers_opponent_damage_and_its_pump() {
    let mut game = scenario(P);
    let mare = put(&mut game, P, "Surge Mare", Zone::Battlefield);
    let green = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let red = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    assert!(!game.can_block_pair(green, mare));
    assert!(game.can_block_pair(red, mare));
    activate(&mut game, mare, 0, None, &[]);
    settle(&mut game);
    assert_eq!(stats(&game, mare), (2, 3));
    attack(&mut game, mare);
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    passes(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.state.players[P.index()].cards_drawn_this_turn, 0);
    act(&mut game, Action::ChooseOptional { accept: true });
    choose(&mut game, |a| matches!(a, Action::Discard { .. }));
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.observe(O).players[O.index()].life, 18);
}

#[test]
fn vaevictis_targets_both_seats_and_uses_actual_sacrifice_receipts() {
    let mut game = scenario(P);
    let dragon = put(
        &mut game,
        P,
        "Vaevictis Asmadi, the Dire",
        Zone::Battlefield,
    );
    let yours = put(&mut game, P, "Forest", Zone::Battlefield);
    let theirs = put(&mut game, O, "Island", Zone::Battlefield);
    let top = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let opposing_top = put(&mut game, O, "Mountain", Zone::Library);
    assert!(game.keywords(dragon).contains(Keywords::FLYING));
    attack(&mut game, dragon);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(theirs),
        },
    );
    for card in [yours, theirs] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    let mut partial = game.clone();
    partial.move_object(theirs, Zone::Hand);
    passes(&mut partial);
    assert_eq!(partial.object_view(top).zone, Zone::Battlefield);
    assert_eq!(partial.object_view(opposing_top).zone, Zone::Library);
    passes(&mut game);
    for id in [yours, theirs] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    for id in [top, opposing_top] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
}

#[test]
fn artifice_master_loyalties_create_a_thopter_draw_and_install_an_emblem() {
    let mut game = scenario(P);
    let walker = play(&mut game, "Tezzeret, Artifice Master");
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 5);
    let mut low = game.clone();
    activate(&mut low, walker, 1, None, &[]);
    settle(&mut low);
    assert_eq!(low.state.players[P.index()].cards_drawn_this_turn, 1);

    activate(&mut game, walker, 0, None, &[]);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 6);
    assert_eq!(tokens(&game).len(), 1);
    let mut threshold = game.clone();
    for _ in 0..2 {
        threshold.begin_step(Step::Cleanup);
        threshold.finish_cleanup();
    }
    threshold.state.step = Step::Main1;
    threshold.give_priority();
    put(&mut threshold, P, "Arcane Signet", Zone::Battlefield);
    put(&mut threshold, P, "Tormod's Crypt", Zone::Battlefield);
    let before = threshold.state.players[P.index()].cards_drawn_this_turn;
    activate(&mut threshold, walker, 1, None, &[]);
    settle(&mut threshold);
    assert_eq!(
        threshold.state.players[P.index()].cards_drawn_this_turn - before,
        2
    );

    low = scenario(P);
    let walker = play(&mut low, "Tezzeret, Artifice Master");
    low.add_counter(walker, CounterKind::Loyalty, 4);
    let permanent = put(&mut low, P, "Island", Zone::Library);
    let nonpermanent = put(&mut low, P, "Cancel", Zone::Library);
    activate(&mut low, walker, 2, None, &[]);
    settle(&mut low);
    assert_eq!(low.object_view(walker).zone, Zone::Graveyard);
    step(&mut low, Step::End);
    passes(&mut low);
    assert!(low.observe(P).search_choice.is_some());
    assert!(low.observe(O).search_choice.is_none());
    reject(&mut low, Action::ChooseSearch { card: nonpermanent });
    act(&mut low, Action::ChooseSearch { card: permanent });
    if low.legal_actions().contains(&Action::FinishSearch) {
        act(&mut low, Action::FinishSearch);
    }
    assert_eq!(low.object_view(permanent).zone, Zone::Battlefield);
}

#[test]
fn cruel_machinist_animates_and_privately_deploys_the_selected_hand_batch() {
    let mut game = scenario(P);
    let walker = play(&mut game, "Tezzeret, Cruel Machinist");
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
    let mut draw = game.clone();
    activate(&mut draw, walker, 0, None, &[]);
    settle(&mut draw);
    assert_eq!(draw.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(draw.counter_count(walker, CounterKind::Loyalty), 5);

    let artifact = put(&mut game, P, "Arcane Signet", Zone::Battlefield);
    let mut animation = game.clone();
    activate(&mut animation, walker, 1, Some(Target::Card(artifact)), &[]);
    settle(&mut animation);
    assert_eq!(animation.object_view(artifact).kinds, 17);
    assert_eq!(stats(&animation, artifact), (5, 5));

    game.add_counter(walker, CounterKind::Loyalty, 3);
    let cards = [
        put(&mut game, P, "Cancel", Zone::Hand),
        put(&mut game, P, "Forest", Zone::Hand),
    ];
    activate(&mut game, walker, 2, None, &[]);
    passes(&mut game);
    for id in cards {
        let object = game.object_ref(id);
        act(
            &mut game,
            Action::ChooseHandCard {
                object: Some(object),
            },
        );
        assert!(game.observe(O).hand_choice.is_none());
    }
    act(&mut game, Action::ChooseHandCard { object: None });
    let public = game.observe(O).face_down_permanents;
    assert_eq!(public.len(), 2);
    for row in public {
        assert!(row.underlying.is_none());
        assert_eq!(row.cause, FaceDownCause::ArtifactCreature);
        assert_eq!(game.object_view(row.object.card).kinds, 17);
        assert_eq!(stats(&game, row.object.card), (5, 5));
    }
}

#[test]
fn bolas_transforms_and_each_back_face_loyalty_uses_its_exact_target() {
    let mut game = scenario(P);
    let discard = put(&mut game, O, "Island", Zone::Hand);
    let dragon = put(&mut game, P, "Nicol Bolas, the Ravager", Zone::Hand);
    reject(&mut game, Action::AnnounceBack { card: dragon });
    cast(&mut game, dragon, None);
    passes(&mut game);
    passes(&mut game);
    act(&mut game, Action::Discard { card: discard });
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(stats(&game, dragon), (4, 4));
    assert!(game.keywords(dragon).contains(Keywords::FLYING));
    activate(&mut game, dragon, 0, None, &[]);
    settle(&mut game);
    assert_eq!(game.object_view(dragon).name(), "Nicol Bolas, the Arisen");
    assert_eq!(game.counter_count(dragon, CounterKind::Loyalty), 7);

    // A transformed permanent keeps the front's mana value (CR 202.3b).
    let mut removal = game.clone();
    let eliminate = put(&mut removal, P, "Eliminate", Zone::Hand);
    let bear = put(&mut removal, O, "Grizzly Bears", Zone::Battlefield);
    act(&mut removal, Action::AnnounceCast { card: eliminate });
    reject(
        &mut removal,
        Action::ChooseTarget {
            target: Target::Card(dragon),
        },
    );
    act(
        &mut removal,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    pay(&mut removal);
    settle(&mut removal);
    assert_eq!(removal.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(removal.object_mana_value(dragon), 4);

    let mut draw = game.clone();
    activate(&mut draw, dragon, 0, None, &[]);
    settle(&mut draw);
    assert_eq!(draw.counter_count(dragon, CounterKind::Loyalty), 9);
    assert_eq!(draw.state.players[P.index()].cards_drawn_this_turn, 2);

    let mut damage = game.clone();
    let giant = put(&mut damage, O, "Hill Giant", Zone::Battlefield);
    act(
        &mut damage,
        Action::AnnounceActivate {
            card: dragon,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut damage,
        Action::ChooseTarget {
            target: Target::Player(O),
        },
    );
    act(
        &mut damage,
        Action::ChooseTarget {
            target: Target::Card(giant),
        },
    );
    pay(&mut damage);
    settle(&mut damage);
    assert_eq!(damage.object_view(giant).zone, Zone::Graveyard);
    assert_eq!(damage.counter_count(dragon, CounterKind::Loyalty), 4);

    let mut reanimation = game.clone();
    let walker = put(&mut reanimation, O, "The Wanderer", Zone::Graveyard);
    activate(&mut reanimation, dragon, 2, Some(Target::Card(walker)), &[]);
    settle(&mut reanimation);
    assert_eq!(reanimation.object_view(walker).controller, P);
    assert_eq!(reanimation.counter_count(walker, CounterKind::Loyalty), 5);

    game.add_counter(dragon, CounterKind::Loyalty, 5);
    let bottom = game.state.players[P.index()].library[0];
    let top = game.top_library_card(P).unwrap();
    activate(&mut game, dragon, 3, Some(Target::Player(P)), &[]);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].library.as_slice(), &[bottom]);
    assert_eq!(game.object_view(top).zone, Zone::Exile);
    assert_eq!(game.object_view(dragon).name(), "Nicol Bolas, the Ravager");
}

#[test]
fn reprinted_flyers_and_wall_admit_the_exact_bodies_and_clean_combat_rules() {
    let mut game = scenario(P);
    let ground = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    let reach = put(&mut game, O, "Giant Spider", Zone::Battlefield);
    for (name, size) in [("Air Elemental", (4, 4)), ("Snapping Drake", (3, 2))] {
        let flyer = play(&mut game, name);
        assert_eq!(stats(&game, flyer), size);
        assert!(game.keywords(flyer).contains(Keywords::FLYING));
        assert!(!game.can_block_pair(ground, flyer));
        assert!(game.can_block_pair(reach, flyer));
    }
    let wall = play(&mut game, "Wall of Mist");
    assert_eq!(stats(&game, wall), (0, 5));
    assert!(game.keywords(wall).contains(Keywords::DEFENDER));
    let mut serpent = scenario(P);
    let source = put(&mut serpent, P, "Frilled Sea Serpent", Zone::Battlefield);
    let blocker = put(&mut serpent, O, "Hill Giant", Zone::Battlefield);
    activate(&mut serpent, source, 0, None, &[]);
    settle(&mut serpent);
    let loss = put(&mut serpent, P, "Kasmina's Transmutation", Zone::Hand);
    cast(&mut serpent, loss, Some(Target::Card(source)));
    settle(&mut serpent);
    assert_eq!(stats(&serpent, source), (1, 1));
    assert!(!serpent.can_block_pair(blocker, source));
    for _ in 0..2 {
        step(&mut serpent, Step::Cleanup);
        serpent.finish_cleanup();
    }
    assert!(serpent.can_block_pair(blocker, source));
}

#[test]
fn reprinted_card_selection_and_draw_programs_are_exact() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Anticipate", Zone::Hand);
    let cards = ["Island", "Mountain", "Forest"].map(|name| put(&mut game, P, name, Zone::Library));
    cast(&mut game, spell, None);
    passes(&mut game);
    let look = game.observe(P).library_selection.unwrap();
    assert_eq!(look.remaining.len(), 3);
    assert!(game.observe(O).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: cards[1] });
    act(&mut game, Action::FinishLibrarySelection);
    for card in [cards[0], cards[2]] {
        act(&mut game, Action::OrderLibraryBottom { card });
    }
    assert_eq!(game.object_view(cards[1]).zone, Zone::Hand);
    assert_eq!(
        &game.state.players[P.index()].library[..2],
        &[cards[2], cards[0]]
    );
    let divination = play(&mut game, "Divination");
    assert_eq!(game.object_view(divination).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
    let mut activation = scenario(P);
    let archaeologist = play(&mut activation, "Mystic Archaeologist");
    activate(&mut activation, archaeologist, 0, None, &[]);
    settle(&mut activation);
    assert_eq!(activation.state.players[P.index()].cards_drawn_this_turn, 2);
}

#[test]
fn reprinted_counters_check_stack_kinds_and_bone_to_ash_draws() {
    for (name, count, any_spell) in [
        ("Bone to Ash", 1, false),
        ("Cancel", 0, true),
        ("Essence Scatter", 0, false),
    ] {
        let mut game = scenario(O);
        let creature = put(&mut game, O, "Grizzly Bears", Zone::Hand);
        let interrupt = put(&mut game, P, name, Zone::Hand);
        cast(&mut game, creature, None);
        let stack = game.state.stack.last().unwrap().source.unwrap().id;
        act(&mut game, Action::Pass);
        cast(&mut game, interrupt, Some(Target::Spell(stack)));
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
        assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, count);
        let mut creature_only = scenario(O);
        let noncreature = put(&mut creature_only, O, "Divination", Zone::Hand);
        let interrupt = put(&mut creature_only, P, name, Zone::Hand);
        cast(&mut creature_only, noncreature, None);
        act(&mut creature_only, Action::Pass);
        assert_eq!(
            creature_only
                .legal_actions()
                .contains(&Action::AnnounceCast { card: interrupt }),
            any_spell
        );
    }
    let mut game = scenario(P);
    let creature = put(&mut game, O, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, P, "Befuddle", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (-1, 3));
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn reprinted_bounce_creatures_and_topdeck_spell_respect_exact_owners() {
    for (name, optional) in [("Exclusion Mage", false), ("Riddlemaster Sphinx", true)] {
        let mut game = scenario(P);
        let source = put(&mut game, P, name, Zone::Hand);
        let ally = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        let target = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        game.change_controller(game.object_ref(target), O);
        cast(&mut game, source, None);
        passes(&mut game);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(ally),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if optional {
            passes(&mut game);
            let mut declined = game.clone();
            act(&mut declined, Action::ChooseOptional { accept: false });
            assert_eq!(declined.object_view(target).zone, Zone::Battlefield);
            act(&mut game, Action::ChooseOptional { accept: true });
        }
        settle(&mut game);
        assert_eq!(game.object_view(target).zone, Zone::Hand);
        assert_eq!(game.object_view(target).owner, P);
    }
    let mut game = scenario(P);
    let target = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    game.change_controller(game.object_ref(target), P);
    let spell = put(&mut game, P, "Totally Lost", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(game.top_library_card(O), Some(target));
}

#[test]
fn reprinted_drake_reinforcements_and_omniscience_keep_their_live_clauses() {
    let mut game = scenario(P);
    let drake = put(&mut game, P, "Enigma Drake", Zone::Hand);
    let spell = put(&mut game, P, "Shock", Zone::Graveyard);
    put(&mut game, P, "Divination", Zone::Graveyard);
    put(&mut game, O, "Cancel", Zone::Graveyard);
    assert_eq!(stats(&game, drake), (2, 4));
    cast(&mut game, drake, None);
    settle(&mut game);
    game.move_object(spell, Zone::Exile);
    assert_eq!(stats(&game, drake), (1, 4));
    play(&mut game, "Heroic Reinforcements");
    assert_eq!(stats(&game, drake), (3, 5));
    let cohort = tokens(&game);
    assert_eq!(cohort.len(), 2);
    for soldier in cohort {
        assert!(soldier.has_subtype("Soldier"));
        assert!(soldier.keywords.contains(Keywords::HASTE));
        assert_eq!(stats(&game, soldier.id), (2, 2));
    }
    let mut free = scenario(P);
    play(&mut free, "Omniscience");
    free.state.players[P.index()].mana = [0; 6];
    let creature = put(&mut free, P, "Air Elemental", Zone::Hand);
    act(
        &mut free,
        Action::AnnounceFree {
            card: creature,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    if free.state.announcing.is_some() {
        pay(&mut free);
    }
    settle(&mut free);
    assert_eq!(free.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(free.state.players[P.index()].mana, [0; 6]);
}
