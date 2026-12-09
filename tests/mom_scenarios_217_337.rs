//! March of the Machine scenarios for collector numbers 217 through 337.

mod support;

use rustmage as _;
use rustmage_core::{cards::*, engine::*};
use support::*;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn start_activation(game: &mut Game, source: CardId, slot: u16) {
    choose(game, |action| {
        matches!(action, Action::AnnounceActivate { card, ability, .. }
            if *card == source && *ability == slot)
    });
}

fn activate(game: &mut Game, source: CardId, slot: u16, target: Option<Target>) {
    start_activation(game, source, slot);
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn choose_cost_clause(game: &mut Game, kind: CastCostClause) {
    let clause = game
        .observe(game.actor().unwrap())
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == kind && !row.paid)
        .unwrap() as u16;
    act(game, Action::ChooseCastCost { clause });
}

fn treasure_count(game: &Game, player: Player) -> usize {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).has_subtype("Treasure"))
        .count()
}

#[test]
fn wrenn_loyalty_and_land_mana_use_owned_receipts() {
    let player = Player::P0;
    let mut game = scenario(player);
    let wrenn = put(&mut game, player, "Wrenn and Realmbreaker", Zone::Hand);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    cast(&mut game, wrenn, None);
    settle(&mut game);
    assert_eq!(game.counter_amounts(wrenn).get(CounterKind::Loyalty), 4);
    let snapshot = game.snapshot();

    start_activation(&mut game, wrenn, 0);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_amounts(wrenn).get(CounterKind::Loyalty), 5);
    assert_eq!(stats(&game, land), (3, 3));
    assert!(game.object_view(land).has_subtype("Elemental"));
    assert_ne!(game.object_view(land).kinds & 2, 0);
    let keywords = game.keywords(land);
    assert!(
        keywords.contains(
            Keywords::HEXPROOF
                .union(Keywords::VIGILANCE)
                .union(Keywords::HASTE)
        )
    );
    choose(&mut game, |action| {
        matches!(action,
        Action::TapGrantedMana { card, production, .. } | Action::AnnounceGrantedMana { card, production, .. }
            if *card == land && *production == [0, 1, 0, 0, 0, 0])
    });

    game.restore(&snapshot).unwrap();
    let nonpermanent = put(&mut game, player, "Shock", Zone::Library);
    let battle = put(&mut game, player, "@fixture/siege-front", Zone::Library);
    activate(&mut game, wrenn, 1, None);
    pass_pair(&mut game);
    let nonpermanent = game.object_ref(nonpermanent);
    let battle = game.object_ref(battle);
    reject(
        &mut game,
        Action::SelectMilled {
            object: nonpermanent,
        },
    );
    act(&mut game, Action::SelectMilled { object: battle });
    assert_eq!(game.object_view(battle.card).zone, Zone::Hand);
    assert_eq!(game.counter_amounts(wrenn).get(CounterKind::Loyalty), 2);

    game.restore(&snapshot).unwrap();
    game.add_counter(wrenn, CounterKind::Loyalty, 3);
    activate(&mut game, wrenn, 2, None);
    settle(&mut game);
    assert_eq!(game.object_view(wrenn).zone, Zone::Graveyard);
    let grave_land = put(&mut game, player, "Forest", Zone::Graveyard);
    act(&mut game, Action::PlayLand { card: grave_land });
    assert!(game.on_battlefield(grave_land));
    let grave_spell = put(&mut game, player, "Savannah Lions", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: grave_spell });
    pay(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(grave_spell));
}

#[test]
fn counter_observers_distinguish_first_recipient_and_printed_activation() {
    let p = Player::P0;
    let mut game = scenario(p);
    let brawler = put(&mut game, p, "Botanical Brawler", Zone::Hand);
    let artisan = put(&mut game, p, "Axgard Artisan", Zone::Battlefield);
    let recluse = put(&mut game, p, "Ruins Recluse", Zone::Battlefield);
    cast(&mut game, brawler, None);
    settle(&mut game);
    assert_eq!(stats(&game, brawler), (2, 2));
    assert!(game.keywords(brawler).contains(Keywords::TRAMPLE));
    assert!(
        game.keywords(recluse)
            .contains(Keywords::REACH.union(Keywords::DEATHTOUCH))
    );
    activate(&mut game, recluse, 0, None);
    settle(&mut game);
    assert_eq!(stats(&game, recluse), (2, 2));
    assert_eq!(stats(&game, brawler), (3, 3));
    let first = put(&mut game, p, "Snakeskin Veil", Zone::Hand);
    cast(&mut game, first, Some(Target::Card(artisan)));
    pass_pair(&mut game);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(stats(&game, brawler), (4, 4));
    assert_eq!(treasure_count(&game, p), 1);
    let second = put(&mut game, p, "Snakeskin Veil", Zone::Hand);
    cast(&mut game, second, Some(Target::Card(artisan)));
    settle(&mut game);
    assert_eq!(stats(&game, brawler), (4, 4));
    assert_eq!(treasure_count(&game, p), 1);
}

#[test]
fn drana_denies_enemy_activations_and_inherits_the_live_donor() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    let provider = put(&mut game, player, "Drana and Linvala", Zone::Battlefield);
    let elf = put(&mut game, opponent, "Llanowar Elves", Zone::Battlefield);
    let donor = put(&mut game, opponent, "Ruins Recluse", Zone::Battlefield);
    reject(&mut game, Action::TapMana { card: elf });
    let inherited = game.observe(player).inherited_abilities;
    let row = inherited
        .iter()
        .find(|row| row.donor.card == donor && row.source.card == provider)
        .unwrap();
    let (source, slot) = (row.source, row.slot);
    act(&mut game, Action::Pass);
    game.state.players[player.index()].mana = [0, 4, 0, 0, 0, 0];
    act(
        &mut game,
        Action::AnnounceInheritedAbility {
            source,
            slot,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, provider), (4, 5));
    assert_eq!(stats(&game, donor), (1, 1));
    assert!(
        game.keywords(provider)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
}

#[test]
fn top_cast_requires_a_matching_face_and_keeps_library_view_private() {
    let p = Player::P0;
    let mut game = scenario(p);
    let errant = put(&mut game, p, "Errant and Giada", Zone::Hand);
    cast(&mut game, errant, None);
    settle(&mut game);
    assert!(
        game.keywords(errant)
            .contains(Keywords::FLASH.union(Keywords::FLYING))
    );
    let ground = put(&mut game, p, "Savannah Lions", Zone::Library);
    let observer = game.observe(p);
    assert_eq!(
        observer.known_library_top[p.index()].unwrap().object.card,
        ground
    );
    assert!(game.observe(p.other()).known_library_top[p.index()].is_none());
    reject(&mut game, Action::AnnounceCast { card: ground });
    let flyer = put(&mut game, p, "Zephyr Winder", Zone::Library);
    cast(&mut game, flyer, None);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().origin,
        Zone::Library
    );
    settle(&mut game);
    assert!(game.on_battlefield(flyer));
    assert_eq!(game.object_view(ground).zone, Zone::Library);
}

#[test]
fn mutagen_counts_exact_transformed_permanents_and_preserves_printed_keywords() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Mutagen Connoisseur", Zone::Hand);
    let incubator = put(&mut game, p, "@token/incubator", Zone::Battlefield);
    game.add_counter(incubator, CounterKind::PlusOne, 2);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (0, 5));
    activate(&mut game, incubator, 0, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (1, 5));
    assert!(
        game.keywords(source)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    game.record_control(game.object_ref(incubator), p.other(), None);
    assert_eq!(stats(&game, source), (0, 5));
}

#[test]
fn omnath_chooses_life_for_one_symbol_and_reveals_to_produce_mana() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Omnath, Locus of All", Zone::Hand);
    game.state.players[p.index()].mana = [1, 1, 0, 1, 1, 0];
    act(&mut game, Action::AnnounceCast { card: source });
    reject(&mut game, Action::ChooseSpellCost { cost: 0 });
    act(&mut game, Action::ChooseSpellCost { cost: 1 });
    act(&mut game, Action::BeginOrderedCosts);
    choose_cost_clause(&mut game, CastCostClause::Life(2));
    choose_cost_clause(&mut game, CastCostClause::Mana);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 18);
    assert!(game.on_battlefield(source));

    let top = put(&mut game, p, "Dragonclaw Strike", Zone::Library);
    game.begin_step(Step::Main1);
    game.prepare_triggers();
    pass_pair(&mut game);
    assert_eq!(
        game.observe(p).known_library_top[p.index()]
            .unwrap()
            .object
            .card,
        top
    );
    assert!(game.observe(p.other()).known_library_top[p.index()].is_none());
    act(&mut game, Action::ChooseOptional { accept: true });
    let production = [0, 1, 0, 1, 1, 0];
    act(&mut game, Action::ChooseMana { production });
    assert_eq!(game.state.players[p.index()].mana, production);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    pass_pair(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0, 0, 3, 0, 0, 0]);
}

#[test]
fn colorless_permanents_use_crew_equip_mana_and_sacrifice_normally() {
    let p = Player::P0;
    let mut game = scenario(p);
    let racer = put(&mut game, p, "Flywheel Racer", Zone::Battlefield);
    let kitesail = put(&mut game, p, "Kitesail", Zone::Battlefield);
    let crew = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let urn = put(&mut game, p, "Urn of Godfire", Zone::Battlefield);
    let target = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    assert!(!game.legal_actions().iter().any(|action| matches!(action,
        Action::ActivateMana { card, .. } | Action::AnnounceMana { card, .. } if *card == racer)));
    start_activation(&mut game, racer, 1);
    let object = game.object_ref(crew);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert_eq!(stats(&game, racer), (3, 2));
    assert!(game.keywords(racer).contains(Keywords::VIGILANCE));
    activate(&mut game, kitesail, 0, Some(Target::Card(racer)));
    settle(&mut game);
    assert_eq!(stats(&game, racer), (4, 2));
    assert!(game.keywords(racer).contains(Keywords::FLYING));

    for source in [racer, urn] {
        choose(&mut game, |action| {
            matches!(action,
            Action::ActivateMana { card, production, .. } | Action::AnnounceMana { card, production, .. }
                if *card == source && *production == [0, 0, 0, 1, 0, 0])
        });
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
    }
    assert!(game.object_view(racer).tapped);
    assert!(!game.object_view(urn).tapped);
    activate(&mut game, urn, 1, Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(game.object_view(urn).zone, Zone::Graveyard);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
}

#[test]
fn convoke_consumers_and_surveyor_apply_their_printed_entering_effects() {
    let p = Player::P0;
    let mut game = scenario(p);
    let hopper = put(&mut game, p, "Halo Hopper", Zone::Hand);
    let referee = put(&mut game, p, "Referee Squad", Zone::Hand);
    let surveyor = put(&mut game, p, "Skittering Surveyor", Zone::Hand);
    let other = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let helpers =
        std::array::from_fn::<_, 3, _>(|_| put(&mut game, p, "Grizzly Bears", Zone::Battlefield));
    game.state.players[p.index()].mana = [0; 6];
    act(&mut game, Action::AnnounceCast { card: hopper });
    act(&mut game, Action::BeginConvoke);
    for card in helpers {
        let object = game.object_ref(card);
        act(
            &mut game,
            Action::ChooseConvoker {
                object,
                contribution: ConvokeContribution::Generic,
            },
        );
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, hopper), (3, 2));
    assert_eq!(game.object_view(hopper).kinds & 17, 17);
    for creature in helpers {
        assert!(game.object_view(creature).tapped);
    }
    game.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    act(&mut game, Action::AnnounceCast { card: referee });
    act(&mut game, Action::BeginConvoke);
    let object = game.object_ref(hopper);
    act(
        &mut game,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::Generic,
        },
    );
    pay(&mut game);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(hopper),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    settle(&mut game);
    assert!(game.object_view(other).tapped);
    assert_eq!(game.counter_amounts(other).get(CounterKind::Stun), 1);
    assert!(game.keywords(referee).contains(Keywords::VIGILANCE));

    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    let land = put(&mut game, p, "Island", Zone::Library);
    let wrong = put(&mut game, p, "Rogue's Passage", Zone::Library);
    cast(&mut game, surveyor, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    reject(&mut game, Action::ChooseSearch { card: wrong });
    act(&mut game, Action::ChooseSearch { card: land });
    if matches!(game.state.pending, Pending::EffectSearch { .. }) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert!(
        game.observe(p.other())
            .known_hand
            .contains(&game.object_ref(land))
    );
}

#[test]
fn orthodoxy_counts_new_phyrexians_winder_untaps_and_yargle_keeps_its_base() {
    let p = Player::P0;
    let mut game = scenario(p);
    let essence = put(&mut game, p, "Essence of Orthodoxy", Zone::Hand);
    let second = put(&mut game, p, "Omnath, Locus of All", Zone::Hand);
    let winder = put(&mut game, p, "Zephyr Winder", Zone::Battlefield);
    let giant = put(&mut game, p, "Yargle and Multani", Zone::Hand);
    cast(&mut game, essence, None);
    settle(&mut game);
    let count_incubators = |g: &Game| {
        g.controlled_token_ids(p)
            .filter(|&id| {
                g.object_view(id).has_subtype("Incubator")
                    && g.counter_amounts(id).get(CounterKind::PlusOne) == 2
            })
            .count()
    };
    assert_eq!(count_incubators(&game), 1);
    act(&mut game, Action::AnnounceCast { card: second });
    act(&mut game, Action::ChooseSpellCost { cost: 0 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(count_incubators(&game), 2);
    cast(&mut game, giant, None);
    settle(&mut game);
    assert_eq!(stats(&game, giant), (18, 6));
    assert!(game.object_view(giant).has_subtype("Frog"));
    assert_eq!(count_incubators(&game), 2);

    game.state.objects[giant as usize].tapped = true;
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(winder),
        target: Target::Player(p.other()),
        amount: 2,
        preventable: true,
        combat: true,
    }]);
    game.prepare_triggers();
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(giant),
        },
    );
    settle(&mut game);
    assert!(!game.object_view(giant).tapped);
    assert!(game.keywords(winder).contains(Keywords::FLYING));
}

fn choose_target(game: &mut Game, target: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
}

fn incubators(game: &Game, player: Player) -> Vec<CardId> {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).has_subtype("Incubator"))
        .collect()
}

#[test]
fn incubate_providers_transform_live_tokens_and_apply_their_bonuses() {
    let p = Player::P0;
    let mut game = scenario(p);
    let sculpted = put(&mut game, p, "Sculpted Perfection", Zone::Hand);
    let vatkeeper = put(&mut game, p, "Elvish Vatkeeper", Zone::Hand);
    cast(&mut game, sculpted, None);
    settle(&mut game);
    let first = incubators(&game, p)[0];
    cast(&mut game, vatkeeper, None);
    settle(&mut game);
    assert_eq!(incubators(&game, p).len(), 2);
    assert_eq!(stats(&game, vatkeeper), (4, 4));
    activate(&mut game, vatkeeper, 0, Some(Target::Card(first)));
    settle(&mut game);
    assert_eq!(stats(&game, first), (5, 5));
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 4);
    assert!(game.object_view(first).has_subtype("Phyrexian"));

    let glissa = put(
        &mut game,
        p,
        "Glissa, Herald of Predation",
        Zone::Battlefield,
    );
    let second = incubators(&game, p)[0];
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    let mut double = game.clone();
    act(&mut double, Action::ChooseMode { mode: 0 });
    settle(&mut double);
    assert_eq!(incubators(&double, p).len(), 3);
    let mut transformed = game.clone();
    act(&mut transformed, Action::ChooseMode { mode: 1 });
    settle(&mut transformed);
    assert!(incubators(&transformed, p).is_empty());
    assert_eq!(stats(&transformed, second), (3, 3));
    act(&mut game, Action::ChooseMode { mode: 2 });
    settle(&mut game);
    let bonus = Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH);
    assert!(game.keywords(glissa).contains(bonus));
    assert!(game.keywords(first).contains(bonus));
    assert!(!game.keywords(second).contains(bonus));
}

#[test]
fn seedpod_chooses_between_counter_placement_and_transforming() {
    let p = Player::P1;
    let mut game = scenario(p);
    let artifact = put(&mut game, p, "Swiftfoot Boots", Zone::Battlefield);
    game.create_tokens(p, Card::from_name("@token/incubator").unwrap(), 1, false);
    let token = incubators(&game, p)[0];
    game.add_counter(token, CounterKind::PlusOne, 2);
    let caretaker = put(&mut game, p, "Seedpod Caretaker", Zone::Hand);
    cast(&mut game, caretaker, None);
    pass_pair(&mut game);
    let mut counter = game.clone();
    act(&mut counter, Action::ChooseMode { mode: 0 });
    choose_target(&mut counter, artifact);
    settle(&mut counter);
    assert_eq!(counter.counter_count(artifact, CounterKind::PlusOne), 1);
    act(&mut game, Action::ChooseMode { mode: 1 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(artifact),
        },
    );
    choose_target(&mut game, token);
    settle(&mut game);
    assert!(game.object_view(token).has_subtype("Phyrexian"));
    assert_eq!(game.counter_count(token, CounterKind::PlusOne), 2);
}

#[test]
fn marshal_rager_and_archivist_resolve_their_exact_selected_objects() {
    let p = Player::P0;
    let mut game = scenario(p);
    let marshal = put(&mut game, p, "Marshal of Zhalfir", Zone::Battlefield);
    game.create_tokens(
        p,
        Card::from_name("@token/mom-knight-vigilance").unwrap(),
        1,
        false,
    );
    let other_knight = game.controlled_token_ids(p).next().unwrap();
    let archivist = put(&mut game, p, "Phyrexian Archivist", Zone::Battlefield);
    let rager = put(&mut game, p, "Stormclaw Rager", Zone::Battlefield);
    let artifact = put(&mut game, p, "Swiftfoot Boots", Zone::Battlefield);
    assert_eq!(stats(&game, marshal), (2, 2));
    assert_eq!(stats(&game, other_knight), (3, 3));
    start_activation(&mut game, marshal, 0);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(marshal),
        },
    );
    choose_target(&mut game, archivist);
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(archivist).tapped);

    start_activation(&mut game, rager, 0);
    let forbidden = game.object_ref(rager);
    reject(
        &mut game,
        Action::ChooseAdditionalCost { object: forbidden },
    );
    let object = game.object_ref(artifact);
    act(&mut game, Action::ChooseAdditionalCost { object });
    if matches!(game.state.pending, Pending::CastCosts { .. }) {
        choose_cost_clause(&mut game, CastCostClause::Mana);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, rager), (3, 3));
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(game.hand_count(p), 1);

    game.state.objects[archivist as usize].tapped = false;
    let enemy_card = put(&mut game, p.other(), "Shock", Zone::Graveyard);
    activate(&mut game, archivist, 0, Some(Target::Card(enemy_card)));
    settle(&mut game);
    assert_eq!(
        game.state.players[p.other().index()].library.first(),
        Some(&enemy_card)
    );
}

#[test]
fn hoplite_copies_yeti_backup_without_moving_the_original_grant() {
    let p = Player::P0;
    let mut game = scenario(p);
    let hoplite = put(&mut game, p, "Mirror-Shield Hoplite", Zone::Battlefield);
    let first = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let yeti = put(&mut game, p, "Cragsmasher Yeti", Zone::Hand);
    cast(&mut game, yeti, None);
    pass_pair(&mut game);
    choose_target(&mut game, first);
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(hoplite),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    for target in [hoplite, first] {
        assert_eq!(stats(&game, target), (4, 4));
        assert!(game.keywords(target).contains(Keywords::TRAMPLE));
    }
    assert!(game.keywords(yeti).contains(Keywords::TRAMPLE));

    let cycling = put(&mut game, p, "Cragsmasher Yeti", Zone::Hand);
    let mountain = put(&mut game, p, "Mountain", Zone::Library);
    activate(&mut game, cycling, 0, None);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseSearch { card: mountain });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(mountain).zone, Zone::Hand);
    assert_eq!(game.object_view(cycling).zone, Zone::Graveyard);
}

#[test]
fn stormsculptor_recognizes_unassisted_convoke_casts_and_protected_battles() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Joyful Stormsculptor", Zone::Hand);
    let hopper = put(&mut game, p, "Halo Hopper", Zone::Hand);
    let battle = put(&mut game, p, "@fixture/siege-front", Zone::Battlefield);
    game.set_battle_protector(game.object_ref(battle), p.other());
    game.add_counter(battle, CounterKind::Defense, 2);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(game.controlled_token_ids(p).count(), 2);
    cast(&mut game, hopper, None);
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 19);
    assert_eq!(game.counter_count(battle, CounterKind::Defense), 1);
}

#[test]
fn surrak_grants_only_nontoken_entrants_growth_and_trumpeter_uses_turn_history() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Surrak and Goreclaw", Zone::Battlefield);
    let trumpeter = put(&mut game, p, "Fairgrounds Trumpeter", Zone::Hand);
    let newcomer = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    cast(&mut game, trumpeter, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (6, 5));
    assert_eq!(stats(&game, trumpeter), (3, 3));
    cast(&mut game, newcomer, None);
    settle(&mut game);
    assert_eq!(stats(&game, newcomer), (3, 3));
    assert!(
        game.keywords(newcomer)
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    game.create_tokens(
        p,
        Card::from_name("@token/mom-elemental-blue-red").unwrap(),
        1,
        false,
    );
    settle(&mut game);
    let token = game.controlled_token_ids(p).next().unwrap();
    assert_eq!(stats(&game, token), (1, 1));
    assert!(!game.keywords(token).contains(Keywords::HASTE));
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(stats(&game, trumpeter), (4, 4));
}

fn combat_hit(game: &mut Game, dealer: CardId, player: Player) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(dealer),
        target: Target::Player(player),
        amount: 2,
        preventable: true,
        combat: true,
    }]);
    game.prepare_triggers();
}

#[test]
fn sword_protects_its_bearer_and_casts_the_card_just_surveilled() {
    let p = Player::P0;
    let mut game = scenario(p);
    let sword = put(&mut game, p, "Sword of Once and Future", Zone::Battlefield);
    let bearer = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let top = put(&mut game, p, "Shock", Zone::Library);
    let underneath = put(&mut game, p, "Forest", Zone::Library);
    activate(&mut game, sword, 0, Some(Target::Card(bearer)));
    settle(&mut game);
    assert_eq!(stats(&game, bearer), (4, 4));
    assert!(
        game.keywords(bearer)
            .contains(Keywords::PROTECTION_BLUE.union(Keywords::PROTECTION_BLACK))
    );
    combat_hit(&mut game, bearer, p.other());
    pass_pair(&mut game);
    assert!(game.observe(p).library_choice.unwrap().surveil);
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Graveyard,
        },
    );
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: underneath,
            destination: LibraryDestination::Top,
        },
    );
    assert_eq!(game.object_view(top).zone, Zone::Graveyard);
    let object = game.object_ref(top);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 16);
    assert_eq!(game.object_view(top).zone, Zone::Exile);
}

fn open_attack(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn pegasus_targets_only_another_ground_attacker_and_terror_pays_before_targeting() {
    let p = Player::P0;
    let mut game = scenario(p);
    let pegasus = put(&mut game, p, "Phyrexian Pegasus", Zone::Battlefield);
    let ground = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let back = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    open_attack(&mut game, &[pegasus, ground]);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(back),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(pegasus),
        },
    );
    choose_target(&mut game, ground);
    settle(&mut game);
    assert!(game.keywords(ground).contains(Keywords::FLYING));
    assert!(!game.keywords(back).contains(Keywords::FLYING));

    let mut game = scenario(p);
    let terror = put(&mut game, p, "Terror of Towashi", Zone::Battlefield);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Graveyard);
    open_attack(&mut game, &[terror]);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    assert_eq!(declined.object_view(creature).zone, Zone::Graveyard);
    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    choose_target(&mut game, creature);
    settle(&mut game);
    let view = game.object_view(creature);
    assert_eq!(view.zone, Zone::Battlefield);
    assert!(view.has_subtype("Bear") && view.has_subtype("Phyrexian"));
}

#[test]
fn seer_observes_one_simultaneous_departure_while_crocodile_incubates() {
    let p = Player::P0;
    let mut game = scenario(p);
    let seer = put(&mut game, p, "Seer of Stolen Sight", Zone::Battlefield);
    let croc = put(&mut game, p, "Injector Crocodile", Zone::Battlefield);
    let shock = put(&mut game, p, "Shock", Zone::Library);
    let attacker = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    game.apply_damage_batch(&[seer, croc].map(|card| DamageEvent {
        source: game.damage_source(attacker),
        target: Target::Card(card),
        amount: 5,
        preventable: true,
        combat: false,
    }));
    game.state_based_actions();
    game.prepare_triggers();
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.stack.len(), 2);
    for _ in 0..4 {
        match game.state.pending {
            Pending::EffectLibrary { .. } => {
                act(
                    &mut game,
                    Action::ArrangeLibrary {
                        card: shock,
                        destination: LibraryDestination::Graveyard,
                    },
                );
                break;
            }
            Pending::Priority => pass_pair(&mut game),
            pending => panic!("unexpected departure continuation {pending:?}"),
        }
    }
    settle(&mut game);
    assert_eq!(game.object_view(shock).zone, Zone::Graveyard);
    let token = incubators(&game, p)[0];
    assert_eq!(game.counter_count(token, CounterKind::PlusOne), 3);

    let hand = put(&mut game, p, "Injector Crocodile", Zone::Hand);
    let swamp = put(&mut game, p, "Swamp", Zone::Library);
    activate(&mut game, hand, 0, None);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseSearch { card: swamp });
    if matches!(game.state.pending, Pending::EffectSearch { .. }) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(swamp).zone, Zone::Hand);
    assert_eq!(incubators(&game, p), [token]);
}

#[test]
fn mascot_keeps_its_four_card_choice_private_and_has_ward_three() {
    let p = Player::P0;
    let mut game = scenario(p);
    let mascot = put(&mut game, p, "Interdisciplinary Mascot", Zone::Hand);
    let cards = ["Forest", "Mountain", "Island", "Swamp"]
        .map(|name| put(&mut game, p, name, Zone::Library));
    cast(&mut game, mascot, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(p).library_selection.unwrap().remaining.len(),
        4
    );
    assert!(game.observe(p.other()).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: cards[1] });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    assert_eq!(game.object_view(cards[1]).zone, Zone::Hand);
    act(&mut game, Action::Pass);
    let removal = put(&mut game, p.other(), "Murder", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(mascot)));
    pass_pair(&mut game);
    assert!(game.legal_actions().iter().any(|action| matches!(action, Action::PayResolutionMana { payment } if payment.iter().sum::<u32>() == 3)));
    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert!(game.on_battlefield(mascot));
}
