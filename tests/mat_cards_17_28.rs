//! Paid gameplay scenarios for Aftermath cards 17–28.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn commit_library_selection(game: &mut Game, cards: &[CardId]) {
    if matches!(game.state.pending, Pending::EffectLibrarySelection { .. }) {
        for &card in cards {
            act(game, Action::SelectLibrary { card });
        }
        if game
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            act(game, Action::FinishLibrarySelection);
        }
    }
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn effect_object(game: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(card),
    }
}

fn reach(game: &mut Game, stop: impl Fn(&Game) -> bool) {
    for _ in 0..24 {
        if stop(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::PutTrigger { .. } | Action::FinishBlockers
            )
        });
    }
    panic!(
        "scenario did not reach the expected choice, pending {:?}",
        game.state.pending
    );
}

#[test]
fn kolaghan_warmonger_attacks_immediately_and_selects_one_dragon_privately() {
    let p = Player::P0;
    let mut game = scenario(p);
    let deep = put(&mut game, p, "Shivan Dragon", Zone::Library);
    let looked: Vec<_> = [
        "Forest",
        "Short Bow",
        "Bear Cub",
        "Shock",
        "Forest",
        "Shivan Dragon",
    ]
    .iter()
    .map(|name| put(&mut game, p, name, Zone::Library))
    .collect();
    let source = put(&mut game, p, "Kolaghan Warmonger", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (3, 2));
    assert!(game.object_view(source).keywords.contains(Keywords::HASTE));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    reach(&mut game, |game| {
        matches!(game.state.pending, Pending::EffectLibrarySelection { .. })
    });
    assert_eq!(
        game.observe(p).library_selection.unwrap().remaining.len(),
        6
    );
    assert!(game.observe(p.other()).library_selection.is_none());
    for card in [looked[2], deep] {
        reject(&mut game, Action::SelectLibrary { card });
    }
    let mut decline = game.clone();
    act(&mut decline, Action::FinishLibrarySelection);
    settle(&mut decline);
    assert_eq!(decline.top_library_card(p), Some(deep));
    assert_eq!(decline.object_view(looked[5]).zone, Zone::Library);

    act(&mut game, Action::SelectLibrary { card: looked[5] });
    act(&mut game, Action::FinishLibrarySelection);
    settle(&mut game);
    assert_eq!(game.top_library_card(p), Some(deep));
    assert_eq!(game.object_view(looked[5]).zone, Zone::Hand);
    assert!(
        game.observe(p.other())
            .objects
            .iter()
            .any(|o| o.id == looked[5])
    );
}

#[test]
fn plargg_and_nassari_give_the_opponent_the_veto_on_the_controllers_upkeep() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Plargg and Nassari", Zone::Hand);
    let own = put(&mut game, p, "Bear Cub", Zone::Library);
    let land = put(&mut game, p, "Forest", Zone::Library);
    let their = put(&mut game, p.other(), "Shivan Dragon", Zone::Library);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (5, 4));

    let mut opposing_turn = game.clone();
    opposing_turn.state.active = p.other();
    opposing_turn.begin_step(Step::Upkeep);
    opposing_turn.prepare_triggers();
    assert!(opposing_turn.state.stack.is_empty());
    assert!(opposing_turn.state.pending_triggers.is_empty());

    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    reach(
        &mut game,
        |game| matches!(game.state.pending, Pending::EffectChoice { player } if player == p.other()),
    );
    let veto_land = effect_object(&game, land);
    reject(&mut game, veto_land);
    let veto = effect_object(&game, own);
    act(&mut game, veto);
    assert_eq!(game.actor(), Some(p));
    let casting = |game: &Game, id| Action::CastExiledDuringResolution {
        object: game.object_ref(id),
        face: CastFace::Normal,
    };
    let invalid = casting(&game, own);
    reject(&mut game, invalid);
    game.state.players[p.index()].mana = [0; 6];
    let free = casting(&game, their);
    act(&mut game, free);
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.object_view(their).zone, Zone::Battlefield);
    assert_eq!(game.object_view(their).controller, p);
    for card in [own, land] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
}

#[test]
fn reckless_handling_checks_the_card_actually_discarded_after_the_search() {
    let p = Player::P0;
    let mut game = scenario(p);
    let artifact = put(&mut game, p, "Short Bow", Zone::Library);
    let nonartifact = put(&mut game, p, "Bear Cub", Zone::Library);
    let spell = put(&mut game, p, "Reckless Handling", Zone::Hand);
    cast(&mut game, spell, None);
    reach(&mut game, |game| {
        matches!(game.state.pending, Pending::EffectSearch { .. })
    });
    reject(&mut game, Action::ChooseSearch { card: nonartifact });
    let mut no_find = game.clone();
    let discarded = put(&mut no_find, p, "Forest", Zone::Hand);
    act(&mut no_find, Action::FinishSearch);
    settle(&mut no_find);
    assert_eq!(no_find.object_view(artifact).zone, Zone::Library);
    assert_eq!(no_find.object_view(discarded).zone, Zone::Graveyard);
    assert_eq!(no_find.state.players[p.other().index()].life, 20);

    let rng = game.state.rng;
    act(&mut game, Action::ChooseSearch { card: artifact });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_ne!(game.state.rng, rng);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.other().index()].life, 18);
    assert_eq!(game.state.players[p.index()].life, 20);
}

#[test]
fn animists_might_reduces_the_legendary_dealers_cost_and_deals_twice_live_power() {
    let p = Player::P0;
    let mut game = scenario(p);
    let legendary = put(
        &mut game,
        p,
        "Kellan, Inquisitive Prodigy",
        Zone::Battlefield,
    );
    let own = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let victim = put(&mut game, p.other(), "Massacre Wurm", Zone::Battlefield);
    let spell = put(&mut game, p, "Animist's Might", Zone::Hand);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, target(victim));
    act(&mut game, target(legendary));
    reject(&mut game, target(own));
    act(&mut game, target(victim));
    finish_targets(&mut game);
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.object_view(legendary).damage, 0);
}

#[test]
fn leyline_immersion_grants_ward_and_five_spell_only_colored_mana() {
    let p = Player::P1;
    let mut game = scenario(p);
    let legendary = put(
        &mut game,
        p,
        "Kellan, Inquisitive Prodigy",
        Zone::Battlefield,
    );
    let ordinary = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let sailor = put(&mut game, p, "Spectral Sailor", Zone::Battlefield);
    let aura = put(&mut game, p, "Leyline Immersion", Zone::Hand);
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    let opposing_shock = put(&mut game, p.other(), "Shock", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: aura });
    reject(&mut game, target(ordinary));
    act(&mut game, target(legendary));
    finish_targets(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(legendary))
    );

    let mut ward = game.clone();
    act(&mut ward, Action::Pass);
    cast(&mut ward, opposing_shock, Some(Target::Card(legendary)));
    reach(&mut ward, |game| {
        game.legal_actions()
            .contains(&Action::DeclineResolutionMana)
    });
    assert!(ward.legal_actions().iter().any(|action| matches!(action,
        Action::PayResolutionMana { payment } if payment.iter().sum::<u32>() == 2
    )));
    act(&mut ward, Action::DeclineResolutionMana);
    settle(&mut ward);
    assert_eq!(ward.object_view(legendary).damage, 0);

    game.state.players[p.index()].mana = [0; 6];
    let production = [0, 4, 0, 1, 0, 0];
    let grantor = game.object_ref(aura);
    act(
        &mut game,
        Action::TapGrantedMana {
            card: legendary,
            grantor,
            production,
        },
    );
    assert!(game.object_view(legendary).tapped);
    assert!(game.observe(p).mana_lots.iter().any(|lot| {
        lot.restriction == ManaRestrictionView::SpellManaValueAtLeast(0)
            && lot.amounts == production
    }));
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: sailor,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    cast(&mut game, shock, Some(Target::Player(p.other())));
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 18);
}

#[test]
fn identical_leyline_grants_keep_both_exact_payment_actions() {
    const DUAL_MANA_LAND: CardRules = CardRules {
        effect: Effect::Land,
        activated: &[ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 1, 0, 1, 0, 0,
            ]))],
            sorcery: false,
            once_per_turn: false,
        }],
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::Plains, &DUAL_MANA_LAND)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let legendary = put(
        &mut game,
        p,
        "Kellan, Inquisitive Prodigy",
        Zone::Battlefield,
    );
    let mut grantors = Vec::new();
    for _ in 0..2 {
        let aura = put(&mut game, p, "Leyline Immersion", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(legendary)));
        settle(&mut game);
        grantors.push(game.object_ref(aura));
    }
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    game.state.players[p.index()].mana = [0; 6];
    act(&mut game, Action::AnnounceCast { card: shock });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    finish_targets(&mut game);

    let saved = game.snapshot();
    let revision = game.revision();
    use rustmage_core::engine::funding::planner::TEST_GRANT_REUSES;
    TEST_GRANT_REUSES.set(0);
    let actions = game.legal_actions();
    // Each grant independently offers every five-unit split containing red.
    // Their feasibility is shared. Their identity and order stay observable.
    let grants = actions
        .iter()
        .filter_map(|a| match a {
            Action::TapGrantedMana {
                card,
                grantor,
                production,
            } if *card == legendary => Some((*grantor, *production)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(grants.len(), 140);
    for (left, right) in grants[..70].iter().zip(&grants[70..]) {
        assert_eq!([left.0, right.0], [grantors[0], grantors[1]]);
        assert_eq!(left.1, right.1);
        assert!(left.1[3] > 0);
    }
    assert!(TEST_GRANT_REUSES.get() >= 70);
    let production = [0, 4, 0, 1, 0, 0];
    for &grantor in &grantors {
        let action = Action::TapGrantedMana {
            card: legendary,
            grantor,
            production,
        };
        let index = actions
            .iter()
            .position(|candidate| candidate == &action)
            .unwrap();
        reject(
            &mut game,
            Action::TapGrantedMana {
                card: legendary,
                grantor,
                production: [0, 5, 0, 0, 0, 0],
            },
        );
        let mut raw = game.clone();
        let mut indexed = game.clone();
        act(&mut raw, action);
        indexed.apply_index(p, revision, index).unwrap();
        assert_eq!(indexed.snapshot(), raw.snapshot());
        assert_eq!(indexed.state.players[p.index()].mana, production);
        assert!(indexed.object_view(legendary).tapped);
        indexed.restore(&saved).unwrap();
        assert_eq!(indexed.snapshot(), saved);
    }
    assert_eq!(game.snapshot(), saved);

    put(&mut game, p, "Plains", Zone::Battlefield);
    game.state.players[p.index()].mana = [0, u32::MAX - 3, 0, 0, 0, 0];
    let with_blue = |blue| Action::TapGrantedMana {
        card: legendary,
        grantor: grantors[0],
        production: [0, blue, 0, 0, 5 - blue, 0],
    };
    let fits = with_blue(2);
    assert!(game.legal_actions().contains(&fits));
    reject(&mut game, with_blue(3));
    act(&mut game, fits);
    choose(&mut game, |action| {
        matches!(action, Action::ActivateMana { production, .. }
        if *production == [0, 1, 0, 1, 0, 0])
    });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 18);
}

fn take_landfall_mana(game: &mut Game) {
    reach(game, |game| {
        matches!(game.state.pending, Pending::EffectMana { .. })
    });
    let actor = game.actor().unwrap();
    let before = game.state.players[actor.index()].mana[4];
    act(
        game,
        Action::ChooseMana {
            production: [0, 0, 0, 0, 1, 0],
        },
    );
    assert_eq!(game.state.players[actor.index()].mana[4], before + 1);
}

#[test]
fn nissa_resurgent_animist_reveals_once_on_the_second_resolved_landfall() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Nissa, Resurgent Animist", Zone::Hand);
    let land = put(&mut game, p, "Forest", Zone::Hand);
    let way = put(&mut game, p, "Open the Way", Zone::Hand);
    let next_elf = put(&mut game, p, "Llanowar Elves", Zone::Library);
    let elf = put(&mut game, p, "Llanowar Elves", Zone::Library);
    let skipped = put(&mut game, p, "Bear Cub", Zone::Library);
    let first_land = put(&mut game, p, "Forest", Zone::Library);
    let second_land = put(&mut game, p, "Forest", Zone::Library);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (3, 3));
    act(&mut game, Action::PlayLand { card: land });
    take_landfall_mana(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(elf).zone, Zone::Library);

    act(&mut game, Action::AnnounceCast { card: way });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    pass_pair(&mut game);
    commit_library_selection(&mut game, &[second_land, first_land]);
    take_landfall_mana(&mut game);
    commit_library_selection(&mut game, &[elf]);
    assert_eq!(game.object_view(elf).zone, Zone::Hand);
    take_landfall_mana(&mut game);
    settle(&mut game);
    assert_eq!(game.hand_count(p), 1);
    assert_eq!(game.top_library_card(p), Some(next_elf));
    assert_eq!(game.object_view(skipped).zone, Zone::Library);
    for card in [first_land, second_land] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
        assert!(game.object_view(card).tapped);
    }
}

#[test]
fn open_the_way_caps_x_at_two_and_moves_only_the_lands_it_reveals() {
    let p = Player::P0;
    let mut game = scenario(p);
    let untouched = put(&mut game, p, "Forest", Zone::Library);
    let second = put(&mut game, p, "Forest", Zone::Library);
    let between = put(&mut game, p, "Bear Cub", Zone::Library);
    let first = put(&mut game, p, "Island", Zone::Library);
    let skipped = put(&mut game, p, "Shock", Zone::Library);
    let spell = put(&mut game, p, "Open the Way", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, Action::ChooseX { value: 3 });
    let mut zero = game.clone();
    act(&mut zero, Action::ChooseX { value: 0 });
    pay(&mut zero);
    pass_pair(&mut zero);
    commit_library_selection(&mut zero, &[]);
    settle(&mut zero);
    assert_eq!(zero.top_library_card(p), Some(skipped));
    assert_eq!(zero.object_view(first).zone, Zone::Library);
    assert_eq!(zero.object_view(second).zone, Zone::Library);

    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    pass_pair(&mut game);
    commit_library_selection(&mut game, &[first, second]);
    settle(&mut game);
    assert_eq!(game.top_library_card(p), Some(untouched));
    for card in [first, second] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
        assert!(game.object_view(card).tapped);
    }
    let bottom = &game.state.players[p.index()].library[..2];
    for card in [skipped, between] {
        assert_eq!(game.object_view(card).zone, Zone::Library);
        assert!(bottom.contains(&card));
    }
}

#[test]
fn tranquil_frillback_pays_up_to_three_green_and_uses_all_three_modes() {
    let p = Player::P1;
    let mut game = scenario(p);
    let artifact = put(&mut game, p.other(), "Short Bow", Zone::Battlefield);
    let creature = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let grave = put(&mut game, p.other(), "Bear Cub", Zone::Graveyard);
    let other_grave = put(&mut game, p, "Forest", Zone::Graveyard);
    let source = put(&mut game, p, "Tranquil Frillback", Zone::Hand);
    cast(&mut game, source, None);
    reach(&mut game, |game| {
        matches!(game.state.pending, Pending::ResolutionX { .. })
    });
    assert_eq!(stats(&game, source), (3, 3));
    reject(&mut game, Action::ChooseX { value: 4 });
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseX { value: 0 });
    settle(&mut decline);
    assert_eq!(decline.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(decline.object_view(grave).zone, Zone::Graveyard);
    assert_eq!(decline.state.players[p.index()].life, 20);

    let payment = |green| Action::PayResolutionMana {
        payment: [0, 0, 0, 0, green, 0],
    };
    let mut one = game.clone();
    act(&mut one, Action::ChooseX { value: 1 });
    act(&mut one, payment(1));
    reject(&mut one, Action::ChooseMode { mode: 7 });
    act(&mut one, Action::ChooseMode { mode: 4 });
    settle(&mut one);
    assert_eq!(one.state.players[p.index()].life, 24);
    assert_eq!(one.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(one.object_view(grave).zone, Zone::Graveyard);

    act(&mut game, Action::ChooseX { value: 3 });
    reject(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 3, 0, 0],
        },
    );
    act(&mut game, payment(3));
    assert!(
        game.legal_actions()
            .contains(&Action::ChooseMode { mode: 7 })
    );
    act(&mut game, Action::ChooseMode { mode: 7 });
    reject(&mut game, target(creature));
    act(&mut game, target(artifact));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    finish_targets(&mut game);
    let mut partial = game.clone();
    partial.move_object(artifact, Zone::Exile);
    settle(&mut partial);
    assert_eq!(partial.object_view(grave).zone, Zone::Exile);
    assert_eq!(partial.state.players[p.index()].life, 24);

    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 24);
    // The artifact is destroyed before the next mode exiles its owner’s graveyard.
    assert_eq!(game.object_view(artifact).zone, Zone::Exile);
    assert_eq!(game.object_view(grave).zone, Zone::Exile);
    assert_eq!(game.object_view(other_grave).zone, Zone::Graveyard);
}

#[test]
fn undercity_upheaval_locks_the_division_and_grants_vigilance_to_every_creature() {
    let p = Player::P0;
    let mut game = scenario(p);
    let a = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let b = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let untargeted = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let grave = [(); 3].map(|_| put(&mut game, p, "Bear Cub", Zone::Graveyard));
    put(&mut game, p, "Forest", Zone::Graveyard);
    put(&mut game, p.other(), "Bear Cub", Zone::Graveyard);
    let spell = put(&mut game, p, "Undercity Upheaval", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, target(other));
    act(&mut game, target(a));
    act(&mut game, target(b));
    finish_targets(&mut game);
    reject(&mut game, Action::AllocateTargetAmount { amount: 0 });
    reject(&mut game, Action::AllocateTargetAmount { amount: 3 });
    act(&mut game, Action::AllocateTargetAmount { amount: 1 });
    act(&mut game, Action::AllocateTargetAmount { amount: 2 });
    pay(&mut game);
    for card in grave {
        game.move_object(card, Zone::Exile);
    }
    settle(&mut game);
    assert_eq!(game.object_view(a).counters.get(CounterKind::PlusOne), 1);
    assert_eq!(game.object_view(b).counters.get(CounterKind::PlusOne), 2);
    assert_eq!(
        game.object_view(untargeted)
            .counters
            .get(CounterKind::PlusOne),
        0
    );
    for card in [a, b, untargeted] {
        assert!(
            game.object_view(card)
                .keywords
                .contains(Keywords::VIGILANCE)
        );
    }
    assert!(
        !game
            .object_view(other)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    game.finish_cleanup();
    assert!(
        !game
            .object_view(untargeted)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
}

#[test]
fn calix_constellation_targets_each_enchantment_entry_and_combat_copies_once() {
    let p = Player::P0;
    let mut game = scenario(p);
    let attacker = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let host = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let calix = put(&mut game, p, "Calix, Guided by Fate", Zone::Hand);
    let aura = put(&mut game, p, "Witness Protection", Zone::Hand);
    let other_aura = put(
        &mut game,
        p.other(),
        "Witness Protection",
        Zone::Battlefield,
    );
    game.state.objects[other_aura as usize].attached_to = Some(game.object_ref(attacker));
    cast(&mut game, calix, None);
    reach(&mut game, |game| {
        game.legal_actions().contains(&target(calix))
    });
    act(&mut game, target(calix));
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(
        game.object_view(calix).counters.get(CounterKind::PlusOne),
        1
    );

    cast(&mut game, aura, Some(Target::Card(host)));
    reach(&mut game, |game| {
        game.legal_actions().contains(&target(calix))
    });
    act(&mut game, target(calix));
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(
        game.object_view(calix).counters.get(CounterKind::PlusOne),
        2
    );

    game.state.objects[calix as usize].summoning_sick = false;
    game.begin_step(Step::BeginCombat);
    pass_pair(&mut game);
    for card in [attacker, calix] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    reach(&mut game, |game| {
        matches!(game.state.pending, Pending::EffectChoice { .. })
    });
    let invalid_legendary = effect_object(&game, calix);
    reject(&mut game, invalid_legendary);
    let invalid_opponent = effect_object(&game, other_aura);
    reject(&mut game, invalid_opponent);
    let copy = effect_object(&game, aura);
    act(&mut game, copy);
    let attachment = game.object_ref(host);
    act(
        &mut game,
        Action::ChooseAuraAttachment { object: attachment },
    );
    reach(&mut game, |game| {
        game.legal_actions().contains(&target(calix))
    });
    act(&mut game, target(calix));
    finish_targets(&mut game);
    settle(&mut game);
    let copies: Vec<_> = game
        .observe(p)
        .objects
        .into_iter()
        .filter(|object| object.zone == Zone::Battlefield && object.copy_recipe.is_some())
        .collect();
    assert_eq!(copies.len(), 1);
    assert_eq!(copies[0].card, game.object_view(aura).card);
    assert_eq!(copies[0].attached_to, Some(attachment));
    assert_eq!(
        game.object_view(calix).counters.get(CounterKind::PlusOne),
        3
    );
}

#[test]
fn campus_renovation_returns_an_artifact_and_allows_paid_play_through_your_next_turn() {
    let p = Player::P1;
    let mut game = scenario(p);
    let artifact = put(&mut game, p, "Short Bow", Zone::Graveyard);
    let wrong_kind = put(&mut game, p, "Bear Cub", Zone::Graveyard);
    let foreign = put(&mut game, p.other(), "Short Bow", Zone::Graveyard);
    let land = put(&mut game, p, "Island", Zone::Library);
    let shock = put(&mut game, p, "Shock", Zone::Library);
    let spell = put(&mut game, p, "Campus Renovation", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    for invalid in [wrong_kind, foreign] {
        reject(&mut game, target(invalid));
    }
    let mut no_target = game.clone();
    finish_targets(&mut no_target);
    pay(&mut no_target);
    settle(&mut no_target);
    assert_eq!(no_target.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(no_target.object_view(shock).zone, Zone::Exile);

    act(&mut game, target(artifact));
    finish_targets(&mut game);
    pay(&mut game);
    let mut stale = game.clone();
    stale.move_object(artifact, Zone::Exile);
    stale.move_object(artifact, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(stale.object_view(shock).zone, Zone::Library);

    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
    for card in [land, shock] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    game.finish_cleanup();
    game.finish_cleanup();
    game.state.active = p;
    game.state.priority = p;
    game.state.step = Step::Main1;
    game.state.pending = Pending::Priority;
    let play = Action::PlayLand { card: land };
    assert!(game.legal_actions().contains(&play));
    let mut expired = game.clone();
    expired.finish_cleanup();
    expired.state.active = p;
    expired.state.priority = p;
    expired.state.step = Step::Main1;
    expired.state.pending = Pending::Priority;
    reject(&mut expired, play.clone());
    reject(&mut expired, Action::AnnounceExile { card: shock });

    act(&mut game, play);
    game.state.players[p.index()].mana = [0; 6];
    reject(&mut game, Action::AnnounceExile { card: shock });
    game.state.players[p.index()].mana[3] = 1;
    act(&mut game, Action::AnnounceExile { card: shock });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    finish_targets(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert_eq!(game.state.players[p.other().index()].life, 18);
}

#[test]
fn cosmic_rebirth_chooses_battlefield_or_hand_for_a_permanent_and_always_gains_three() {
    let p = Player::P1;
    let mut game = scenario(p);
    let low = put(&mut game, p, "Short Bow", Zone::Graveyard);
    let high = put(&mut game, p, "Shivan Dragon", Zone::Graveyard);
    let wrong = put(&mut game, p, "Shock", Zone::Graveyard);
    let foreign = put(&mut game, p.other(), "Short Bow", Zone::Graveyard);
    let spell = put(&mut game, p, "Cosmic Rebirth", Zone::Hand);
    game.state.active = p.other();
    game.state.step = Step::End;
    act(&mut game, Action::AnnounceCast { card: spell });
    for invalid in [wrong, foreign] {
        reject(&mut game, target(invalid));
    }
    let mut over = game.clone();
    act(&mut over, target(high));
    finish_targets(&mut over);
    pay(&mut over);
    settle(&mut over);
    assert_eq!(over.object_view(high).zone, Zone::Hand);
    assert_eq!(over.state.players[p.index()].life, 23);

    act(&mut game, target(low));
    finish_targets(&mut game);
    pay(&mut game);
    let mut stale = game.clone();
    stale.move_object(low, Zone::Exile);
    stale.move_object(low, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(low).zone, Zone::Graveyard);
    assert_eq!(stale.state.players[p.index()].life, 20);

    pass_pair(&mut game);
    let mut hand = game.clone();
    act(&mut hand, Action::FinishGraveyardReturn);
    settle(&mut hand);
    assert_eq!(hand.object_view(low).zone, Zone::Hand);
    assert_eq!(hand.state.players[p.index()].life, 23);

    let object = game.object_ref(low);
    act(&mut game, Action::SelectGraveyardReturn { object });
    settle(&mut game);
    assert_eq!(game.object_view(low).zone, Zone::Battlefield);
    assert_eq!(game.state.players[p.index()].life, 23);
}
