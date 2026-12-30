use super::*;

const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const BLUE_GREEN: Mana = [0, 1, 0, 0, 1, 0];

#[test]
fn recluse_retriggers_and_starrix_uses_the_last_mutation_count_even_after_a_bounce() {
    let p = Player::P1;
    let mut g = scenario(p);
    let body = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let spider = put(&mut g, p, "Glowstone Recluse", Zone::Hand);
    let cat = put(&mut g, p, "Auspicious Starrix", Zone::Hand);
    let mut ordinary = g.clone();
    cast(&mut ordinary, spider, None);
    settle(&mut ordinary);
    assert_eq!(ordinary.counter_count(spider, CounterKind::PlusOne), 0);
    mutate(&mut g, spider, body, 3, GREEN, true);
    settle(&mut g);
    assert_eq!(g.counter_count(body, CounterKind::PlusOne), 2);
    assert_eq!(stats(&g, body), (4, 5));
    let stop = put(&mut g, p, "Mountain", Zone::Library);
    let mammoth = put(&mut g, p, "Honey Mammoth", Zone::Library);
    let skip = put(&mut g, p, "Shock", Zone::Library);
    let island = put(&mut g, p, "Island", Zone::Library);
    mutate(&mut g, cat, body, 5, GREEN, false);
    assert_eq!(g.mutation_count(g.object_ref(body)), 2);
    assert_eq!(g.state.stack.len(), 2);
    let mut bounced = g.clone();
    let answer = put(&mut bounced, p, "Unsummon", Zone::Hand);
    cast(&mut bounced, answer, Some(Target::Card(body)));
    for child in [&mut g, &mut bounced] {
        settle(child);
        assert_eq!(child.top_library_card(p), Some(stop));
        assert_eq!(child.object_view(skip).zone, Zone::Exile);
        assert!(child.on_battlefield(mammoth));
        assert!(child.on_battlefield(island));
        assert_eq!(child.state.players[p.index()].life_gained_this_turn, 4);
    }
    assert!(g.keywords(body).contains(Keywords::REACH));
    assert_eq!(g.counter_count(body, CounterKind::PlusOne), 4);
    for id in [body, spider, cat] {
        assert_eq!(bounced.object_view(id).zone, Zone::Hand);
    }
}

#[test]
fn symbiote_follows_the_mutating_permanent_but_still_gains_life_if_it_leaves() {
    let p = Player::P0;
    for self_mutation in [true, false] {
        let mut g = scenario(p);
        let observer = put(&mut g, p, "Essence Symbiote", Zone::Battlefield);
        let body = if self_mutation {
            observer
        } else {
            put(&mut g, p, "Grizzly Bears", Zone::Battlefield)
        };
        put(&mut g, p.other(), "Essence Symbiote", Zone::Battlefield);
        let part = put(&mut g, p, "Parcelbeast", Zone::Hand);
        mutate(&mut g, part, body, 0, BLUE_GREEN, true);
        assert_eq!(g.state.stack.len(), 1);
        let mut gone = g.clone();
        let answer = put(&mut gone, p, "Unsummon", Zone::Hand);
        cast(&mut gone, answer, Some(Target::Card(body)));
        settle(&mut gone);
        assert_eq!(gone.object_view(body).zone, Zone::Hand);
        assert_eq!(gone.state.players[p.index()].life_gained_this_turn, 2);
        settle(&mut g);
        assert_eq!(g.counter_count(body, CounterKind::PlusOne), 1);
        assert_eq!(stats(&g, body), (3, 5));
        assert_eq!(g.state.players[p.index()].life_gained_this_turn, 2);
        assert_eq!(g.state.players[p.other().index()].life_gained_this_turn, 0);
    }
}

#[test]
fn gemrazer_checks_opposing_control_twice_and_a_failed_merge_does_not_destroy() {
    let p = Player::P0;
    let mut g = scenario(p);
    let body = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let part = put(&mut g, p, "Gemrazer", Zone::Hand);
    let own = put(&mut g, p, "Gingerbrute", Zone::Battlefield);
    let human = put(&mut g, p, "Novice Inspector", Zone::Battlefield);
    let artifact = put(&mut g, p.other(), "Gingerbrute", Zone::Battlefield);
    let enchantment = put(&mut g, p.other(), "Doubling Season", Zone::Battlefield);
    let action = mutate_action(&g, part, 1, [0, 0, 0, 0, 2, 0]);
    act(&mut g, action);
    reject(&mut g, target(human));
    reject(&mut g, target(artifact));
    aim(&mut g, Target::Card(body));
    pay(&mut g);
    let mut missed = g.clone();
    let answer = put(&mut missed, p, "Unsummon", Zone::Hand);
    cast(&mut missed, answer, Some(Target::Card(body)));
    settle(&mut missed);
    assert!(missed.on_battlefield(part));
    assert!(missed.on_battlefield(artifact));
    assert!(missed.on_battlefield(enchantment));
    resolve(&mut g);
    branch(&mut g, Action::ChooseMutationPlacement { on_top: true });
    assert!(g.keywords(body).contains(Keywords::REACH));
    assert!(g.keywords(body).contains(Keywords::TRAMPLE));
    reject(&mut g, target(own));
    for id in [artifact, enchantment] {
        let mut child = g.clone();
        aim(&mut child, Target::Card(id));
        let mut changed = child.clone();
        changed.record_control(changed.object_ref(id), p, None);
        settle(&mut changed);
        assert!(changed.on_battlefield(id));
        settle(&mut child);
        assert_eq!(child.object_view(id).zone, Zone::Graveyard);
    }
}

#[test]
fn greathorn_can_miss_but_a_found_basic_enters_tapped() {
    let p = Player::P1;
    let mut g = scenario(p);
    let body = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let part = put(&mut g, p, "Migratory Greathorn", Zone::Hand);
    let basic = put(&mut g, p, "Island", Zone::Library);
    let other = put(&mut g, p, "Evolving Wilds", Zone::Library);
    mutate(&mut g, part, body, 2, GREEN, true);
    resolve(&mut g);
    reject(&mut g, Action::ChooseSearch { card: other });
    let mut miss = g.clone();
    let rng = miss.state.rng;
    act(&mut miss, Action::FinishSearch);
    settle(&mut miss);
    assert_ne!(miss.state.rng, rng);
    assert_eq!(miss.object_view(basic).zone, Zone::Library);
    act(&mut g, Action::ChooseSearch { card: basic });
    assert!(g.observe(p.other()).search_choice.is_none());
    act(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert!(g.object_view(basic).tapped);
    assert!(g.on_battlefield(basic));
}

#[test]
fn parcelbeast_gives_an_existing_creature_a_private_land_or_hand_activation() {
    let p = Player::P0;
    for land in [true, false] {
        let mut g = scenario(p);
        let body = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let part = put(&mut g, p, "Parcelbeast", Zone::Hand);
        let top = put(
            &mut g,
            p,
            if land { "Island" } else { "Shock" },
            Zone::Library,
        );
        mutate(&mut g, part, body, 0, BLUE_GREEN, false);
        assert_eq!(stats(&g, body), (2, 2));
        choose(
            &mut g,
            |a| matches!(a,Action::AnnounceInheritedAbility{source,..} if source.card==body),
        );
        pay(&mut g);
        assert!(g.object_view(body).tapped);
        resolve(&mut g);
        assert!(g.observe(p.other()).library_selection.is_none());
        let mut take = g.clone();
        act(&mut take, Action::FinishLibrarySelection);
        settle(&mut take);
        assert_eq!(take.object_view(top).zone, Zone::Hand);
        assert!(take.observe(p.other()).known_hand.is_empty());
        let select = Action::SelectLibrary { card: top };
        if land {
            act(&mut g, select);
            branch(&mut g, Action::FinishLibrarySelection);
            settle(&mut g);
            assert!(g.on_battlefield(top));
            assert!(!g.state.land_played);
        } else {
            reject(&mut g, select);
        }
    }
}

#[test]
fn dross_scorpion_recognizes_itself_under_a_nonartifact_mutation() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Dross Scorpion", Zone::Battlefield);
    let part = put(&mut g, p, "Parcelbeast", Zone::Hand);
    let bow = put(&mut g, p, "Short Bow", Zone::Battlefield);
    g.state.objects[bow as usize].tapped = true;
    mutate(&mut g, part, source, 0, BLUE_GREEN, true);
    settle(&mut g);
    assert_eq!(g.object_view(source).kinds & 16, 0);

    let other = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    g.move_object(other, Zone::Graveyard);
    g.prepare_triggers();
    assert_eq!(g.state.pending, Pending::Priority);
    assert!(g.state.stack.is_empty());

    let murder = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(source)));
    resolve(&mut g);
    let order = g.observe(p).merge_ordering_choice.unwrap();
    let first = *order.components.iter().find(|o| o.card == part).unwrap();
    branch(&mut g, Action::ChooseMergeOrder { first });
    assert!(
        g.legal_actions().contains(&target(bow)),
        "the source itself died"
    );
    aim(&mut g, Target::Card(bow));
    assert_eq!(g.state.stack.len(), 1);
    resolve(&mut g);
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert!(!g.object_view(bow).tapped);
}
