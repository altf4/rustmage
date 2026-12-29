use super::*;

fn next_own_turn(g: &mut Game, controller: Player) {
    for next in [controller.other(), controller] {
        g.begin_step(Step::End);
        g.give_priority();
        passes(g);
        assert_eq!(g.state.active, next);
    }
}

fn select(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn optional(g: &mut Game, accept: bool) {
    let a = Action::ChooseOptional { accept };
    reach(g, &a);
    act(g, a);
}

#[test]
fn bloodsky_checks_each_berserker_attack_and_its_retained_red_counts_only_yours() {
    let p = Player::P0;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Bloodline Pretender", Zone::Battlefield);
    put(&mut g, p.other(), "Bloodline Pretender", Zone::Battlefield);
    let s = enter(&mut g, p, "The Bloodsky Massacre");
    settle(&mut g);
    let demon = creature_tokens(&g, p, 9299)[0].id;
    assert_eq!(stats(&g, demon), (2, 3));
    assert!(g.keywords(demon).contains(Keywords::MENACE));
    chapter(&mut g, s);
    settle(&mut g);
    let mut combat = g.clone();
    combat.state.step = Step::Attackers;
    combat.state.pending = Pending::Attackers;
    act(&mut combat, Action::Attack { card: own });
    act(&mut combat, Action::FinishAttackers);
    settle(&mut combat);
    assert_eq!(combat.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(combat.state.players[p.index()].life, 19);
    g.state.players[p.index()].mana = [0; 6];
    chapter(&mut g, s);
    settle(&mut g);
    assert!(
        g.observe(p)
            .mana_lots
            .iter()
            .any(|lot| lot.retention == ManaRetention::Turn && lot.amounts == [0, 0, 0, 2, 0, 0])
    );
    passes(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0, 0, 0, 2, 0, 0]);
}

#[test]
fn firja_grants_the_angel_its_own_smaller_power_destruction_then_temporary_double_strike() {
    let p = Player::P1;
    let mut g = scenario(p);
    let angel = put(&mut g, p, "Serra Angel", Zone::Battlefield);
    let opposing = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
    let weak = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let s = enter(&mut g, p, "Firja's Retribution");
    settle(&mut g);
    let warrior = creature_tokens(&g, p, 9294)[0].id;
    assert_eq!(stats(&g, warrior), (4, 4));
    assert!(
        g.keywords(warrior)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    chapter(&mut g, s);
    settle(&mut g);
    let a = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a,Action::AnnounceSelfGrantedAbility{source,..} if source.card==angel))
        .unwrap();
    act(&mut g, a);
    reject(&mut g, select(opposing));
    choose_target(&mut g, Target::Card(weak));
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(angel).tapped);
    assert_eq!(g.object_view(weak).zone, Zone::Graveyard);
    chapter(&mut g, s);
    settle(&mut g);
    assert!(g.keywords(warrior).contains(Keywords::DOUBLE_STRIKE));
    assert!(g.keywords(angel).contains(Keywords::DOUBLE_STRIKE));
    assert!(!g.keywords(opposing).contains(Keywords::DOUBLE_STRIKE));
    g.finish_cleanup();
    assert!(!g.keywords(warrior).contains(Keywords::DOUBLE_STRIKE));
}

#[test]
fn forging_creates_a_treasure_twice_and_reveals_either_halvar_or_an_equipment() {
    let p = Player::P0;
    let mut g = scenario(p);
    let equipment = put(&mut g, p, "Short Bow", Zone::Library);
    let halvar = spawn(
        &mut g,
        p,
        Card::from_name("Halvar, God of Battle // Sword of the Realms").unwrap(),
        Zone::Library,
    );
    let giant = put(&mut g, p, "Hill Giant", Zone::Library);
    let s = enter(&mut g, p, "Forging the Tyrite Sword");
    settle(&mut g);
    assert_eq!(creature_tokens(&g, p, 5302).len(), 1);
    chapter(&mut g, s);
    settle(&mut g);
    assert_eq!(creature_tokens(&g, p, 5302).len(), 2);
    chapter(&mut g, s);
    reach(&mut g, &Action::ChooseSearch { card: equipment });
    reject(&mut g, Action::ChooseSearch { card: giant });
    for card in [equipment, halvar] {
        let mut selected = g.clone();
        act(&mut selected, Action::ChooseSearch { card });
        if selected.legal_actions().contains(&Action::FinishSearch) {
            act(&mut selected, Action::FinishSearch);
        }
        settle(&mut selected);
        assert_eq!(selected.object_view(card).zone, Zone::Hand);
        assert_eq!(
            selected.observe(p.other()).zone_reveals[0].card,
            selected.object_view(card).card
        );
        assert!(selected.state.players[p.index()].library.contains(&giant));
    }
}

#[test]
fn narfi_mills_both_players_allows_one_from_each_graveyard_and_resets_paid_access_each_chapter() {
    let p = Player::P1;
    let mut g = scenario(p);
    let walker = put(&mut g, p, "Liliana of the Veil", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Grizzly Bears", Zone::Library);
    let unrelated = put(&mut g, p.other(), "Bear Cub", Zone::Exile);
    let blocked = put(&mut g, p.other(), "Shock", Zone::Graveyard);
    let own_count = g.state.players[p.index()].library.len();
    let other_count = g.state.players[p.other().index()].library.len();
    let s = enter(&mut g, p, "King Narfi's Betrayal");
    passes(&mut g);
    assert_eq!(g.state.players[p.index()].library.len(), own_count - 4);
    assert_eq!(
        g.state.players[p.other().index()].library.len(),
        other_count - 4
    );
    let ineligible = Action::SelectResolutionExile {
        object: g.object_ref(blocked),
    };
    reject(&mut g, ineligible);
    let mut declined = g.clone();
    act(&mut declined, Action::FinishEffectChoice);
    assert_eq!(declined.object_view(foreign).zone, Zone::Graveyard);
    for id in [walker, foreign] {
        let a = Action::SelectResolutionExile {
            object: g.object_ref(id),
        };
        act(&mut g, a);
    }
    act(&mut g, Action::FinishEffectChoice);
    settle(&mut g);
    assert!(g.observe(p).exile_permissions.is_empty());
    for _ in 0..2 {
        chapter(&mut g, s);
        settle(&mut g);
        let permissions = g.observe(p).exile_permissions;
        for id in [walker, foreign] {
            assert!(permissions.iter().any(|r| r.object == g.object_ref(id)
                && r.player == p
                && r.spend_any_color
                && r.cast_only));
        }
        reject(&mut g, Action::AnnounceExile { card: unrelated });
        let mut casting = g.clone();
        casting.state.players[p.index()].mana = [0, 2, 0, 0, 0, 0];
        act(&mut casting, Action::AnnounceExile { card: foreign });
        pay(&mut casting);
        settle(&mut casting);
        assert_eq!(casting.object_view(foreign).controller, p);
        assert_eq!(casting.object_view(foreign).owner, p.other());
        next_own_turn(&mut g, p);
    }
}

fn foretell(g: &mut Game, id: CardId) {
    let a = Action::AnnounceForetell {
        object: g.object_ref(id),
    };
    act(g, a);
    choose(g, |a| matches!(a, Action::PayForetell { .. }));
}

#[test]
fn niko_defies_destiny_counts_owned_foretold_cards_and_restricts_mana_and_graveyard_targets() {
    let p = Player::P1;
    let mut g = scenario(p);
    let first = put(&mut g, p, "Sarulf's Packmate", Zone::Hand);
    let second = put(&mut g, p, "Mammoth Growth", Zone::Hand);
    foretell(&mut g, first);
    foretell(&mut g, second);
    put(&mut g, p, "Sarulf's Packmate", Zone::Exile);
    let specific = put(&mut g, p, "Mammoth Growth", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Sarulf's Packmate", Zone::Graveyard);
    let plain = put(&mut g, p, "Opt", Zone::Hand);
    let normal = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let s = enter(&mut g, p, "Niko Defies Destiny");
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 24);
    chapter(&mut g, s);
    g.state.players[p.index()].mana = [0; 6];
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [1, 1, 0, 0, 0, 0]);
    reject(&mut g, Action::AnnounceCast { card: plain });
    let third = put(&mut g, p, "Sarulf's Packmate", Zone::Hand);
    foretell(&mut g, third);
    assert_eq!(g.object_view(third).zone, Zone::Exile);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    chapter(&mut g, s);
    reject(&mut g, select(foreign));
    reject(&mut g, select(normal));
    choose_target(&mut g, Target::Card(specific));
    settle(&mut g);
    assert_eq!(g.object_view(specific).zone, Zone::Hand);
}

#[test]
fn raven_creates_a_bird_then_privately_inspects_the_damaged_hand_and_places_an_outside_card() {
    let p = Player::P0;
    let mut g = scenario(p);
    let setting = Game::new_with_outside(
        Config {
            decks: [vec![Card::Forest; 40], vec![Card::Island; 40]],
            seed: 7,
            starting_player: p,
            deck_rules: DeckRules::Freeform,
        },
        OutsideGameConfig {
            mode: OutsideGameMode::CasualCollection,
            pools: [vec![Card::Mountain], vec![Card::Island]],
        },
    )
    .unwrap();
    g.state.outside_game = setting.state.outside_game;
    let flier = put(&mut g, p, "Spectral Sailor", Zone::Battlefield);
    let secret = put(&mut g, p.other(), "Shock", Zone::Hand);
    let s = enter(&mut g, p, "The Raven's Warning");
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
    let bird = creature_tokens(&g, p, 5616)[0].id;
    assert!(g.keywords(bird).contains(Keywords::FLYING));
    assert_eq!(stats(&g, bird), (1, 1));
    chapter(&mut g, s);
    settle(&mut g);
    let mut combat = g.clone();
    combat.state.step = Step::Attackers;
    combat.state.pending = Pending::Attackers;
    act(&mut combat, Action::Attack { card: flier });
    act(&mut combat, Action::FinishAttackers);
    reach(&mut combat, &Action::FinishBlockers);
    act(&mut combat, Action::FinishBlockers);
    let finish = Action::ChooseHandCard { object: None };
    reach(&mut combat, &finish);
    assert!(
        combat
            .observe(p)
            .hand_choice
            .unwrap()
            .inspected_cards
            .unwrap()
            .iter()
            .any(|o| o.id == secret)
    );
    assert!(combat.observe(p.other()).hand_choice.is_none());
    act(&mut combat, finish);
    assert_eq!(combat.state.players[p.index()].cards_drawn_this_turn, 1);
    chapter(&mut g, s);
    let offer = Action::ChooseOutsideCard { index: 0 };
    reach(&mut g, &offer);
    assert_eq!(
        g.observe(p).outside_choice.unwrap().pool,
        Some(vec![Card::Mountain])
    );
    assert!(g.observe(p.other()).outside_choice.unwrap().pool.is_none());
    let mut declined = g.clone();
    act(&mut declined, Action::DeclineOutsideCards);
    act(&mut g, offer);
    assert_eq!(
        g.observe(p).known_library_top[p.index()].unwrap().card,
        Card::Mountain
    );
    assert!(g.observe(p.other()).known_library_top[p.index()].is_none());
}

#[test]
fn showdown_exiles_four_for_next_turn_and_its_two_watchers_target_only_your_creatures() {
    let p = Player::P1;
    let mut g = scenario(p);
    let mine = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut g, p, "Bear Cub", Zone::Library);
    let top = put(&mut g, p, "Island", Zone::Library);
    let s = enter(&mut g, p, "Showdown of the Skalds");
    settle(&mut g);
    let rows = g.observe(p).exile_permissions;
    assert_eq!(rows.len(), 4);
    assert!(rows.iter().all(|row| row.player == p
        && row.expiry == ExilePlayExpiry::EndOfNextTurn
        && !row.cast_only));
    act(&mut g, Action::PlayLand { card: top });
    assert!(g.on_battlefield(top));
    for n in 1..=2 {
        chapter(&mut g, s);
        settle(&mut g);
        g.state.players[p.index()].mana = [8; 6];
        if n == 1 {
            act(&mut g, Action::AnnounceExile { card: spell });
            pay(&mut g);
        } else {
            let other = put(&mut g, p, "Grizzly Bears", Zone::Hand);
            cast(&mut g, other, None);
        }
        reach(&mut g, &select(mine));
        reject(&mut g, select(enemy));
        choose_target(&mut g, Target::Card(mine));
        settle(&mut g);
        assert_eq!(g.counter_count(mine, CounterKind::PlusOne), n);
        next_own_turn(&mut g, p);
    }
}

#[test]
fn three_seasons_mills_returns_only_own_snow_permanents_and_shuffles_by_owner() {
    let p = Player::P0;
    let mut g = scenario(p);
    let snow = put(&mut g, p, "Snow-Covered Forest", Zone::Library);
    let second = put(&mut g, p, "Icehide Troll", Zone::Library);
    let other = put(&mut g, p.other(), "Snow-Covered Forest", Zone::Graveyard);
    let ordinary = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let three = put(&mut g, p, "Giant Growth", Zone::Library);
    let extra = put(&mut g, p, "Divination", Zone::Graveyard);
    let fourth = put(&mut g, p, "Shock", Zone::Graveyard);
    let s = enter(&mut g, p, "The Three Seasons");
    settle(&mut g);
    for id in [snow, second, three] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    {
        // Exercise the type mask independently of which types have been
        // printed on snow cards so far.
        use rustmage_core::cards::authored::{CardExtras, CardRules};
        const SNOW_BATTLE: CardRules = CardRules {
            effect: Effect::Permanent,
            extras: &CardExtras {
                snow: true,
                ..CardExtras::EMPTY
            },
            ..CardRules::EMPTY
        };
        let siege = Card::from_name("@fixture/siege-front").unwrap();
        let _rules = fixture_rules::activate(&[(siege, &SNOW_BATTLE)]);
        let mut branch = g.clone();
        let battle = spawn(&mut branch, p, siege, Zone::Graveyard);
        chapter(&mut branch, s);
        assert!(
            branch.legal_actions().contains(&select(battle)),
            "a snow Battle is a permanent card"
        );
        choose_target(&mut branch, Target::Card(battle));
        settle(&mut branch);
        assert_eq!(branch.object_view(battle).zone, Zone::Hand);
    }
    chapter(&mut g, s);
    for id in [other, ordinary] {
        reject(&mut g, select(id));
    }
    let mut decline = g.clone();
    act(&mut decline, Action::FinishTargets);
    settle(&mut decline);
    assert_eq!(decline.object_view(second).zone, Zone::Graveyard);
    act(&mut g, select(snow));
    choose_target(&mut g, Target::Card(second));
    settle(&mut g);
    assert_eq!(g.object_view(snow).zone, Zone::Hand);
    assert_eq!(g.object_view(second).zone, Zone::Hand);
    chapter(&mut g, s);
    passes(&mut g);
    for id in [ordinary, three, extra, other] {
        let a = effect_object(&g, id);
        act(&mut g, a);
    }
    settle(&mut g);
    assert_eq!(g.object_view(fourth).zone, Zone::Graveyard);
    assert!(g.state.players[p.index()].library.contains(&extra));
    assert!(g.state.players[p.other().index()].library.contains(&other));
}

#[test]
fn trickster_optional_exchanges_require_a_shared_type_in_chapter_two_and_the_last_drains() {
    let p = Player::P0;
    let mut g = scenario(p);
    let mine = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let theirs = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let gear = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let opposing = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let wrong = put(&mut g, p.other(), "Leyline of Hope", Zone::Battlefield);
    let s = enter(&mut g, p, "The Trickster-God's Heist");
    reject(&mut g, select(gear));
    act(&mut g, select(mine));
    choose_target(&mut g, Target::Card(theirs));
    let mut declined = g.clone();
    optional(&mut declined, false);
    assert_eq!(declined.object_view(mine).controller, p);
    optional(&mut g, true);
    settle(&mut g);
    assert_eq!(g.object_view(mine).controller, p.other());
    assert_eq!(g.object_view(theirs).controller, p);
    chapter(&mut g, s);
    for id in [mine, land] {
        reject(&mut g, select(id));
    }
    act(&mut g, select(gear));
    reject(&mut g, select(wrong));
    choose_target(&mut g, Target::Card(opposing));
    optional(&mut g, true);
    settle(&mut g);
    assert_eq!(g.object_view(gear).controller, p.other());
    assert_eq!(g.object_view(opposing).controller, p);
    chapter(&mut g, s);
    choose_target(&mut g, Target::Player(p.other()));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 23);
    assert_eq!(g.state.players[p.other().index()].life, 17);
}
