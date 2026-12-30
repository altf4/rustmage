//! Played checks of Kaladesh's artifact and land definitions.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const ENERGY: PlayerCounterKind = PlayerCounterKind::Energy;

fn ability(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn finish_cost(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn activate(game: &mut Game, card: CardId, slot: u16) {
    act(game, ability(card, slot));
    finish_cost(game);
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    finish_cost(game);
}

fn reach(game: &mut Game, wanted: impl Fn(&Game) -> bool) {
    for _ in 0..72 {
        if wanted(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
            )
        });
    }
    panic!("artifact scenario checkpoint was not reached");
}

fn resolve(game: &mut Game) {
    reach(game, |game| {
        game.state.pending == Pending::Priority
            && game.state.stack.is_empty()
            && game.state.resolving.is_none()
    });
}

fn energy(game: &Game) -> u64 {
    game.state.players[P.index()].player_counter(ENERGY)
}

fn give_energy(game: &mut Game, amount: u64) {
    game.state.players[P.index()].add_player_counter(ENERGY, amount);
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn choose_cost(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::ChooseAdditionalCost { object });
    if game
        .legal_actions()
        .contains(&Action::FinishAdditionalCostGroup)
    {
        act(game, Action::FinishAdditionalCostGroup);
    }
    finish_cost(game);
}

fn token_count(game: &Game, factory: u16) -> usize {
    game.observe(P)
        .objects
        .iter()
        .filter(|object| {
            object.zone == Zone::Battlefield
                && object.controller == P
                && object.card == Card::from_catalogue_id(factory)
        })
        .count()
}

#[test]
fn automaton_and_steed_fabricate_the_exact_counter_or_servo() {
    for (name, base, haste) in [
        ("Accomplished Automaton", (5, 7), false),
        ("Iron League Steed", (2, 2), true),
    ] {
        for accept in [false, true] {
            let mut game = scenario(P);
            let source = put(&mut game, P, name, Zone::Hand);
            cast(&mut game, source, None);
            pass_pair(&mut game);
            assert_eq!(stats(&game, source), base);
            assert_eq!(
                game.object_view(source).keywords.contains(Keywords::HASTE),
                haste
            );
            pass_pair(&mut game);
            act(&mut game, Action::ChooseOptional { accept });
            settle(&mut game);
            assert_eq!(
                game.counter_count(source, CounterKind::PlusOne),
                if accept { 1 } else { 0 }
            );
            assert_eq!(token_count(&game, 5487), usize::from(!accept));
        }
    }
}

#[test]
fn aether_hub_can_tap_for_colorless_or_spend_its_entry_energy_for_blue() {
    let mut game = scenario(P);
    game.state.players[P.index()].mana = [0; 6];
    let source = put(&mut game, P, "Aether Hub", Zone::Hand);
    act(&mut game, Action::PlayLand { card: source });
    settle(&mut game);
    assert_eq!(energy(&game), 1);
    assert!(!game.object_view(source).tapped);

    let mut colorless = game.clone();
    act(
        &mut colorless,
        Action::ActivateMana {
            card: source,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 0, 0, 0, 0, 1],
        },
    );
    assert_eq!(energy(&colorless), 1);
    assert_eq!(colorless.state.players[P.index()].mana, [0, 0, 0, 0, 0, 1]);
    let blue = Action::ActivateMana {
        card: source,
        ability: 1,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: [0, 1, 0, 0, 0, 0],
    };
    let before = game.snapshot();
    act(&mut game, blue.clone());
    assert_eq!(energy(&game), 0);
    assert_eq!(game.state.players[P.index()].mana, [0, 1, 0, 0, 0, 0]);
    assert!(game.object_view(source).tapped && game.state.stack.is_empty());
    game.restore(&before).unwrap();
    assert!(
        game.state.players[P.index()].try_pay_counter_cost(PlayerCounterCost {
            kind: ENERGY,
            amount: 1
        })
    );
    reject(&mut game, blue);
    assert!(!game.object_view(source).tapped);
}

#[test]
fn reservoir_counts_every_cast_on_resolution_and_requires_fifty_life() {
    let mut game = scenario(P);
    let early = put(&mut game, P, "Shock", Zone::Hand);
    let source = put(&mut game, P, "Aetherflux Reservoir", Zone::Hand);
    let first = put(&mut game, P, "Shock", Zone::Hand);
    let second = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, early, Some(Target::Player(Q)));
    settle(&mut game);
    cast(&mut game, source, None);
    settle(&mut game);
    cast(&mut game, first, Some(Target::Player(Q)));
    if game.actor() == Some(Q) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, second, Some(Target::Player(Q)));
    resolve(&mut game);
    assert_eq!(game.state.players[P.index()].life, 28);
    game.state.players[P.index()].life = 49;
    reject(&mut game, ability(source, 0));
    let mut exactly = game.clone();
    exactly.state.players[P.index()].life = 50;
    act(&mut exactly, ability(source, 0));
    target(&mut exactly, Target::Player(Q));
    assert_eq!(exactly.state.players[P.index()].life, 0);
    assert!(exactly.outcome().is_some());
    game.state.players[P.index()].life = 51;
    act(&mut game, ability(source, 0));
    target(&mut game, Target::Player(Q));
    assert_eq!(game.state.players[P.index()].life, 1);
    settle(&mut game);
    assert!(game.state.players[Q.index()].life <= 0);
}

#[test]
fn panharmonicon_doubles_decoction_on_creature_entry_and_module_bounces_its_target() {
    let mut game = scenario(P);
    put(&mut game, P, "Panharmonicon", Zone::Battlefield);
    let module = put(&mut game, P, "Decoction Module", Zone::Battlefield);
    let creature = put(&mut game, P, "Ornithopter", Zone::Hand);
    let noncreature = put(&mut game, P, "Mind Stone", Zone::Hand);
    let forest = put(&mut game, P, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: forest });
    settle(&mut game);
    cast(&mut game, noncreature, None);
    settle(&mut game);
    assert_eq!(energy(&game), 0);
    cast(&mut game, creature, None);
    resolve(&mut game);
    assert_eq!(energy(&game), 2);
    act(&mut game, ability(module, 0));
    target(&mut game, Target::Card(creature));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert!(game.object_view(module).tapped);
}

#[test]
fn deadlock_enters_tapped_then_buys_a_tap_and_activation_lock() {
    let mut game = scenario(P);
    let trap = put(&mut game, P, "Deadlock Trap", Zone::Hand);
    let elf = put(&mut game, Q, "Llanowar Elves", Zone::Battlefield);
    cast(&mut game, trap, None);
    settle(&mut game);
    assert!(game.object_view(trap).tapped);
    assert_eq!(energy(&game), 2);
    game.state.objects[trap as usize].tapped = false;
    act(&mut game, ability(trap, 0));
    target(&mut game, Target::Card(elf));
    settle(&mut game);
    assert_eq!(energy(&game), 1);
    assert!(game.object_view(elf).tapped);
    game.state.objects[elf as usize].tapped = false;
    act(&mut game, Action::Pass);
    reject(
        &mut game,
        Action::ActivateMana {
            card: elf,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 0, 0, 0, 1, 0],
        },
    );
}

#[test]
fn tower_is_instant_sorcery_only_and_its_exact_energy_cost_funds_damage() {
    let mut game = scenario(P);
    let tower = put(&mut game, P, "Dynavolt Tower", Zone::Battlefield);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, bear, None);
    settle(&mut game);
    assert_eq!(energy(&game), 0);
    cast(&mut game, shock, Some(Target::Player(Q)));
    settle(&mut game);
    assert_eq!(energy(&game), 2);
    reject(&mut game, ability(tower, 0));
    give_energy(&mut game, 3);
    act(&mut game, ability(tower, 0));
    target(&mut game, Target::Player(Q));
    settle(&mut game);
    assert_eq!(energy(&game), 0);
    assert!(game.object_view(tower).tapped);
    assert_eq!(game.state.players[Q.index()].life, 15);
}

#[test]
fn fabrication_and_animation_modules_use_exact_counter_events_and_recipients() {
    let mut game = scenario(P);
    let fabrication = put(&mut game, P, "Fabrication Module", Zone::Battlefield);
    let animation = put(&mut game, P, "Animation Module", Zone::Battlefield);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    activate(&mut game, fabrication, 0);
    reach(&mut game, |game| {
        matches!(game.state.pending, Pending::Targets { .. })
    });
    target(&mut game, Target::Card(bear));
    reach(&mut game, |game| {
        matches!(game.state.pending, Pending::ResolutionMana { .. })
    });
    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    settle(&mut game);
    assert_eq!(energy(&game), 1);
    assert_eq!(game.counter_count(bear, CounterKind::PlusOne), 1);
    assert_eq!(token_count(&game, 5487), 1);

    let mut player = game.clone();
    act(&mut player, ability(animation, 0));
    target(&mut player, Target::Player(P));
    let energy_choice = Action::SelectTargetPlayerCounter { counter: ENERGY };
    reach(&mut player, |game| {
        game.legal_actions().contains(&energy_choice)
    });
    act(&mut player, energy_choice);
    reach(&mut player, |game| {
        matches!(game.state.pending, Pending::Targets { .. })
    });
    target(&mut player, Target::Card(bear));
    reach(&mut player, |game| {
        matches!(game.state.pending, Pending::ResolutionMana { .. })
    });
    act(&mut player, Action::DeclineResolutionMana);
    settle(&mut player);
    assert_eq!(energy(&player), 2);
    assert_eq!(player.counter_count(bear, CounterKind::PlusOne), 2);

    act(&mut game, ability(animation, 0));
    target(&mut game, Target::Card(bear));
    let counter = Action::ChooseTargetExistingCounterKindToPut {
        counter: CounterKind::PlusOne,
    };
    reach(&mut game, |game| game.legal_actions().contains(&counter));
    act(&mut game, counter);
    reach(&mut game, |game| {
        matches!(game.state.pending, Pending::ResolutionMana { .. })
    });
    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert_eq!(game.counter_count(bear, CounterKind::PlusOne), 2);
    assert_eq!(token_count(&game, 5487), 1);
}

#[test]
fn eager_construct_offers_both_scries_and_keeps_each_look_private() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Eager Construct", Zone::Hand);
    let own = put(&mut game, P, "Island", Zone::Library);
    let other = put(&mut game, Q, "Mountain", Zone::Library);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(P));
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.actor(), Some(Q));
    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.observe(P).known_library_top[Q.index()].is_none());
    assert!(game.observe(Q).known_library_top[P.index()].is_none());
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: own,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_eq!(game.top_library_card(P), Some(own));
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: other,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_eq!(game.state.players[P.index()].library[0], own);
    assert_eq!(game.state.players[Q.index()].library[0], other);
}

#[test]
fn pummeler_doubles_its_live_power_and_whirlermaker_makes_a_flying_thopter() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Electrostatic Pummeler", Zone::Hand);
    let maker = put(&mut game, P, "Whirlermaker", Zone::Battlefield);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(energy(&game), 3);
    game.add_counter(source, CounterKind::PlusOne, 2);
    activate(&mut game, source, 0);
    settle(&mut game);
    assert_eq!(energy(&game), 0);
    assert_eq!(stats(&game, source), (6, 6));
    reject(&mut game, ability(source, 0));
    activate(&mut game, maker, 0);
    settle(&mut game);
    assert!(game.object_view(maker).tapped);
    assert_eq!(token_count(&game, 5266), 1);
    let thopter = game
        .observe(P)
        .objects
        .into_iter()
        .find(|object| object.card == Card::from_catalogue_id(5266))
        .unwrap();
    assert!(thopter.keywords.contains(Keywords::FLYING));
    assert_eq!(stats(&game, thopter.id), (1, 1));
}

#[test]
fn orrery_gives_both_players_an_extra_land_and_rechecks_the_active_hand() {
    for active in [P, Q] {
        let mut game = scenario(active);
        put(&mut game, P, "Ghirapur Orrery", Zone::Battlefield);
        let lands: Vec<_> = (0..3)
            .map(|_| put(&mut game, active, "Island", Zone::Hand))
            .collect();
        for &land in &lands[..2] {
            act(&mut game, Action::PlayLand { card: land });
        }
        reject(&mut game, Action::PlayLand { card: lands[2] });
    }
    let mut game = scenario(Q);
    put(&mut game, P, "Ghirapur Orrery", Zone::Battlefield);
    put(&mut game, P, "Island", Zone::Hand);
    game.begin_step(Step::Upkeep);
    assert_eq!(game.state.pending_triggers.len(), 1);
    game.prepare_triggers();
    let mut blocked = game.clone();
    put(&mut blocked, Q, "Mountain", Zone::Hand);
    settle(&mut blocked);
    assert_eq!(blocked.state.players[Q.index()].library.len(), 8);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].library.len(), 5);
    assert_eq!(game.state.players[P.index()].library.len(), 8);
}

fn keep_scrying_cards(game: &mut Game) {
    while let Some(action) = game.legal_actions().into_iter().find(|action| {
        matches!(
            action,
            Action::ArrangeLibrary {
                destination: LibraryDestination::Top,
                ..
            }
        )
    }) {
        act(game, action);
    }
}

#[test]
fn puzzleknots_repeat_the_same_entry_and_sacrifice_programs() {
    let mut game = scenario(P);
    let glass = put(&mut game, P, "Glassblower's Puzzleknot", Zone::Hand);
    let wood = put(&mut game, P, "Woodweaver's Puzzleknot", Zone::Hand);
    let top = put(&mut game, P, "Island", Zone::Library);
    cast(&mut game, glass, None);
    for _ in 0..2 {
        pass_pair(&mut game);
    }
    assert_eq!(energy(&game), 0);
    let keep = Action::ArrangeLibrary {
        card: top,
        destination: LibraryDestination::Top,
    };
    assert!(game.legal_actions().contains(&keep));
    assert!(game.observe(P).library_choice.is_some());
    assert!(game.observe(Q).library_choice.is_none());
    keep_scrying_cards(&mut game);
    settle(&mut game);
    assert_eq!(energy(&game), 2);
    activate(&mut game, glass, 0);
    assert_eq!(game.object_view(glass).zone, Zone::Graveyard);
    pass_pair(&mut game);
    keep_scrying_cards(&mut game);
    settle(&mut game);
    assert_eq!(energy(&game), 4);
    cast(&mut game, wood, None);
    settle(&mut game);
    assert_eq!(energy(&game), 7);
    assert_eq!(game.state.players[P.index()].life, 23);
    activate(&mut game, wood, 0);
    assert_eq!(game.object_view(wood).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(energy(&game), 10);
    assert_eq!(game.state.players[P.index()].life, 26);
}

#[test]
fn multiform_wonder_selects_each_modifier_at_resolution_and_pays_energy() {
    let mut game = scenario(P);
    let wonder = put(&mut game, P, "Multiform Wonder", Zone::Hand);
    cast(&mut game, wonder, None);
    settle(&mut game);
    assert_eq!(energy(&game), 3);
    for (mode, keyword) in [
        (0, Keywords::FLYING),
        (1, Keywords::VIGILANCE),
        (2, Keywords::LIFELINK),
    ] {
        let mut branch = game.clone();
        activate(&mut branch, wonder, 0);
        assert_eq!(energy(&branch), 2);
        let pick = Action::ChooseKeyword { index: mode };
        assert!(!branch.legal_actions().contains(&pick));
        pass_pair(&mut branch);
        act(&mut branch, pick);
        assert!(branch.object_view(wonder).keywords.contains(keyword));
    }
    for (accept, expected) in [(true, (5, 1)), (false, (1, 5))] {
        let mut branch = game.clone();
        activate(&mut branch, wonder, 1);
        assert_eq!(energy(&branch), 2);
        pass_pair(&mut branch);
        act(&mut branch, Action::ChooseOptional { accept });
        assert_eq!(stats(&branch, wonder), expected);
    }
}

#[test]
fn marvel_counts_each_controlled_departure_and_casts_from_its_private_six_card_offer() {
    let mut death = scenario(P);
    put(&mut death, P, "Aetherworks Marvel", Zone::Battlefield);
    put(&mut death, P, "Mind Stone", Zone::Battlefield);
    put(&mut death, P, "Grizzly Bears", Zone::Battlefield);
    put(&mut death, Q, "Grizzly Bears", Zone::Battlefield);
    let cleansing = put(&mut death, P, "Planar Cleansing", Zone::Hand);
    cast(&mut death, cleansing, None);
    resolve(&mut death);
    assert_eq!(energy(&death), 3);

    let mut game = scenario(P);
    let marvel = put(&mut game, P, "Aetherworks Marvel", Zone::Battlefield);
    let eligible = put(&mut game, P, "Grizzly Bears", Zone::Library);
    give_energy(&mut game, 5);
    reject(&mut game, ability(marvel, 0));
    give_energy(&mut game, 1);
    activate(&mut game, marvel, 0);
    assert!(game.object_view(marvel).tapped);
    assert_eq!(energy(&game), 0);
    pass_pair(&mut game);
    let own = game.observe(P).library_cast_look.unwrap();
    assert!(!own.public);
    assert_eq!(own.cards.len(), 6);
    assert_eq!(own.cards[0].id, eligible);
    assert!(game.observe(Q).library_cast_look.is_none());
    let object = game.object_ref(eligible);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    finish_cost(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    resolve(&mut game);
    assert_eq!(game.object_view(eligible).zone, Zone::Battlefield);
    assert!(game.observe(P).library_cast_look.is_none());
}

#[test]
fn courier_exiles_a_hidden_exact_card_and_sacrifices_itself_to_recover_it() {
    let mut game = scenario(P);
    let courier = put(&mut game, P, "Bomat Courier", Zone::Hand);
    let other = put(&mut game, P, "Bomat Courier", Zone::Battlefield);
    let mountain = put(&mut game, P, "Mountain", Zone::Battlefield);
    let original = put(&mut game, P, "Island", Zone::Library);
    let hidden = Card::from_name("Island").unwrap();
    cast(&mut game, courier, None);
    settle(&mut game);
    reach(&mut game, |game| game.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: courier });
    act(&mut game, Action::FinishAttackers);
    resolve(&mut game);
    assert_eq!(game.state.objects[original as usize].zone, Zone::Exile);
    assert!(game.exiled_face_down(game.object_ref(original)));
    for viewer in [P, Q] {
        assert!(
            game.observe(viewer)
                .objects
                .iter()
                .all(|object| object.id != original || object.card != hidden)
        );
    }
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    let announcement = ability(courier, 0);
    let mut short = game.clone();
    short.state.objects[mountain as usize].tapped = true;
    reject(&mut short, announcement.clone());

    for nonempty in [false, true] {
        let mut branch = game.clone();
        let discarded = nonempty
            .then(|| ["Forest", "Mind Stone"].map(|name| put(&mut branch, P, name, Zone::Hand)));
        assert_eq!(
            branch.observe(P).players[P.index()].hand_count,
            if nonempty { 2 } else { 0 }
        );
        assert!(branch.legal_actions().contains(&announcement));
        act(&mut branch, announcement.clone());
        act(&mut branch, Action::TapMana { card: mountain });
        finish_cost(&mut branch);
        assert!(branch.object_view(mountain).tapped);
        assert_eq!(branch.object_view(courier).zone, Zone::Graveyard);
        if let Some(discarded) = discarded {
            for card in discarded {
                assert_eq!(branch.object_view(card).zone, Zone::Graveyard);
            }
        }
        assert!(branch.exiled_face_down(branch.object_ref(original)));
        settle(&mut branch);
        assert_eq!(branch.object_view(original).zone, Zone::Hand);
        assert_eq!(branch.object_view(other).zone, Zone::Battlefield);
    }
}

#[test]
fn inventors_fair_checks_the_artifact_threshold_for_upkeep_and_search() {
    let mut game = scenario(P);
    let fair = put(&mut game, P, "Inventors' Fair", Zone::Battlefield);
    put(&mut game, P, "Mind Stone", Zone::Battlefield);
    put(&mut game, P, "Ornithopter", Zone::Battlefield);
    let hit = put(&mut game, P, "Mind Stone", Zone::Library);
    reject(&mut game, ability(fair, 1));
    let mut mana = game.clone();
    choose(&mut mana, |action| {
        matches!(action,
            Action::ActivateMana { card, ability: 0, production, .. }
                if *card == fair && *production == [0, 0, 0, 0, 0, 1]
        )
    });
    assert!(mana.object_view(fair).tapped);
    put(&mut game, P, "Darksteel Citadel", Zone::Battlefield);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 21);
    activate(&mut game, fair, 1);
    assert_eq!(game.state.objects[fair as usize].zone, Zone::Graveyard);
    let found = Action::ChooseSearch { card: hit };
    reach(&mut game, |game| game.legal_actions().contains(&found));
    act(&mut game, found);
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    resolve(&mut game);
    assert_eq!(game.object_view(hit).zone, Zone::Hand);
}

#[test]
fn key_discards_for_an_optional_target_and_can_pay_to_draw_as_it_untaps() {
    let mut game = scenario(P);
    let key = put(&mut game, P, "Key to the City", Zone::Battlefield);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let discarded = put(&mut game, P, "Island", Zone::Hand);
    let retained = put(&mut game, P, "Forest", Zone::Hand);
    let drawn = put(&mut game, P, "Mountain", Zone::Library);
    let mut empty = game.clone();
    empty.move_object(discarded, Zone::Graveyard);
    empty.move_object(retained, Zone::Graveyard);
    reject(&mut empty, ability(key, 0));
    let mut no_target = game.clone();
    for (branch, recipient) in [(&mut game, Some(creature)), (&mut no_target, None)] {
        act(branch, ability(key, 0));
        if let Some(card) = recipient {
            act(
                branch,
                Action::ChooseTarget {
                    target: Target::Card(card),
                },
            );
        }
        if branch.legal_actions().contains(&Action::FinishTargets) {
            act(branch, Action::FinishTargets);
        }
        let object = branch.object_ref(drawn);
        reject(branch, Action::ChooseAdditionalCost { object });
        choose_cost(branch, discarded);
        assert_eq!(branch.object_view(discarded).zone, Zone::Graveyard);
        assert_eq!(branch.object_view(retained).zone, Zone::Hand);
        resolve(branch);
        assert_eq!(branch.object_view(key).zone, Zone::Battlefield);
        assert!(branch.object_view(key).tapped);
        assert_eq!(
            branch
                .object_view(creature)
                .keywords
                .contains(Keywords::CANT_BE_BLOCKED),
            recipient.is_some()
        );
    }
    reach(&mut game, |game| {
        game.state.active == P && game.state.turn > 3 && game.state.step == Step::Upkeep
    });
    game.state.players[P.index()].mana[5] = 2;
    reach(&mut game, |game| {
        matches!(game.state.pending, Pending::ResolutionMana { .. })
    });
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    resolve(&mut decline);
    assert_eq!(decline.object_view(drawn).zone, Zone::Library);
    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    resolve(&mut game);
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
}

#[test]
fn colossus_counts_only_noncreature_artifact_value_and_pays_two_artifacts_to_return() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Metalwork Colossus", Zone::Hand);
    put(&mut game, P, "Mind Stone", Zone::Battlefield);
    put(&mut game, P, "Renegade Freighter", Zone::Battlefield);
    put(&mut game, P, "Clockwork Servant", Zone::Battlefield);
    put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: source });
    assert_eq!(
        game.observe(P)
            .attempt
            .unwrap()
            .locked_cost
            .unwrap()
            .generic,
        6
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, source), (10, 10));

    let mut game = scenario(P);
    let source = put(&mut game, P, "Metalwork Colossus", Zone::Graveyard);
    let one = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    reject(&mut game, ability(source, 0));
    let two = put(&mut game, P, "Darksteel Citadel", Zone::Battlefield);
    act(&mut game, ability(source, 0));
    choose_cost(&mut game, one);
    choose_cost(&mut game, two);
    assert_eq!(game.object_view(one).zone, Zone::Graveyard);
    assert_eq!(game.object_view(two).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Hand);
}

#[test]
fn timepiece_mills_then_exiles_itself_to_shuffle_its_exact_graveyard_targets() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Perpetual Timepiece", Zone::Battlefield);
    let first = put(&mut game, P, "Island", Zone::Library);
    let second = put(&mut game, P, "Mountain", Zone::Library);
    let foreign = put(&mut game, Q, "Mountain", Zone::Graveyard);
    activate(&mut game, source, 0);
    settle(&mut game);
    assert!(game.object_view(source).tapped);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    act(&mut game, ability(source, 1));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(second),
        },
    );
    act(&mut game, Action::FinishTargets);
    finish_cost(&mut game);
    assert_eq!(game.state.objects[source as usize].zone, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.state.objects[first as usize].zone, Zone::Library);
    assert_eq!(game.state.objects[second as usize].zone, Zone::Library);
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
}

#[test]
fn scrounger_exiles_another_creature_to_return_and_still_cannot_block() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Scrapheap Scrounger", Zone::Graveyard);
    let wrong = put(&mut game, P, "Mountain", Zone::Graveyard);
    reject(&mut game, ability(source, 0));
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    act(&mut game, ability(source, 0));
    for card in [source, wrong] {
        let object = game.object_ref(card);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    choose_cost(&mut game, creature);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Exile);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    assert!(
        game.object_view(source)
            .keywords
            .contains(Keywords::CANT_BLOCK)
    );
    assert_eq!(stats(&game, source), (3, 2));
}

#[test]
fn stash_mills_five_then_offers_a_newly_milled_or_prior_artifact_for_the_top() {
    let mut game = scenario(P);
    let stash = put(&mut game, P, "Sequestered Stash", Zone::Battlefield);
    let prior = put(&mut game, P, "Mind Stone", Zone::Graveyard);
    let newly_milled = put(&mut game, P, "Ornithopter", Zone::Library);
    let mut mana = game.clone();
    choose(&mut mana, |action| {
        matches!(action,
            Action::ActivateMana { card, ability: 0, production, .. }
                if *card == stash && *production == [0, 0, 0, 0, 0, 1]
        )
    });
    assert!(mana.object_view(stash).tapped);
    activate(&mut game, stash, 1);
    assert_eq!(game.object_view(stash).zone, Zone::Graveyard);
    let prior = Action::ChooseEffectObject {
        object: game.object_ref(prior),
    };
    reach(&mut game, |game| game.legal_actions().contains(&prior));
    assert_eq!(game.state.players[P.index()].library.len(), 4);
    let pick = Action::ChooseEffectObject {
        object: game.object_ref(newly_milled),
    };
    act(&mut game, pick);
    settle(&mut game);
    assert_eq!(game.top_library_card(P), Some(newly_milled));
    assert_eq!(game.state.players[P.index()].library.len(), 5);
}
