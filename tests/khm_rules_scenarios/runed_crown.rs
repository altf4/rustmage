use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SEARCH: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::SearchGraveyardHandAndOrLibraryAttachedToSource(SearchFilter::Subtype(
                "Rune",
            )),
        ],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn enter_source(game: &mut Game, owner: Player) -> CardId {
    let gear = put(game, owner, "Short Bow", Zone::Hand);
    cast(game, gear, None);
    pass_pair(game);
    assert_eq!(game.state.stack.len(), 1);
    gear
}

fn open_search(game: &mut Game, graveyard: bool, hand: bool, library: bool) {
    pass_pair(game);
    act(game, Action::ChooseOptional { accept: true });
    act(
        game,
        Action::ChooseGraveyardHandLibrarySearchZones {
            graveyard,
            hand,
            library,
        },
    );
}

fn finish_both_ways(game: &mut Game) {
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|action| *action == Action::FinishSearch)
        .unwrap();
    indexed
        .apply_index(indexed.actor().unwrap(), indexed.revision(), index)
        .unwrap();
    act(game, Action::FinishSearch);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, Action::FinishSearch);
    assert_eq!(game.snapshot(), indexed.snapshot());
}

#[test]
fn a_rune_from_each_zone_enters_attached_and_only_a_searched_library_is_shuffled() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Short Bow").unwrap(), &SEARCH)]);
    let owner = Player::P1;
    let mut game = scenario(owner);
    put(&mut game, owner, "Short Bow", Zone::Battlefield);
    let zones = [Zone::Hand, Zone::Graveyard, Zone::Library];
    let runes = zones.map(|zone| put(&mut game, owner, "Rune of Flight", zone));
    let wrong = put(&mut game, owner, "Pacifism", Zone::Hand);
    let foreign = put(&mut game, owner.other(), "Rune of Flight", Zone::Graveyard);
    let gear = enter_source(&mut game, owner);
    for (i, search_library) in [(0, false), (1, false), (2, true), (0, true)] {
        let mut branch = game.clone();
        let chosen = runes[i];
        open_search(&mut branch, i == 1, i == 0, search_library);
        reject(&mut branch, Action::ChooseSearch { card: wrong });
        reject(&mut branch, Action::ChooseSearch { card: foreign });
        for (j, &card) in runes.iter().enumerate() {
            if j != i && !(j == 2 && search_library) {
                reject(&mut branch, Action::ChooseSearch { card });
            }
        }
        if i == 1 {
            reject(&mut branch, Action::FinishSearch);
        }
        act(&mut branch, Action::ChooseSearch { card: chosen });
        let private = branch.observe(owner).hand_library_search.unwrap();
        assert_eq!(private.selected, Some(branch.object_ref(chosen)));
        let public = branch.observe(owner.other()).hand_library_search.unwrap();
        assert!(public.cards.is_none() && public.selected.is_none());
        let mut expected_rng = branch.state.rng;
        let mut expected_library: Vec<_> = branch.state.players[owner.index()]
            .library
            .iter()
            .copied()
            .filter(|&id| id != chosen)
            .collect();
        if search_library {
            expected_rng.shuffle(&mut expected_library);
        }
        finish_both_ways(&mut branch);
        assert_eq!(branch.state.rng, expected_rng);
        assert_eq!(
            branch.state.players[owner.index()].library.as_slice(),
            expected_library
        );
        assert_eq!(branch.object_view(chosen).zone, Zone::Battlefield);
        assert_eq!(
            branch.object_view(chosen).attached_to,
            Some(branch.object_ref(gear))
        );
        for (j, &card) in runes.iter().enumerate() {
            if i != j {
                assert_eq!(branch.object_view(card).zone, zones[j]);
            }
        }
        assert!(branch.observe(owner.other()).zone_reveals.is_empty());
        settle(&mut branch);
        assert_eq!(branch.state.players[owner.index()].cards_drawn_this_turn, 1);
    }
}

#[test]
fn declining_or_failing_to_find_keeps_every_rune_private() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Short Bow").unwrap(), &SEARCH)]);
    let owner = Player::P0;
    let mut game = scenario(owner);
    let hand = put(&mut game, owner, "Rune of Flight", Zone::Hand);
    let library = put(&mut game, owner, "Rune of Sustenance", Zone::Library);
    enter_source(&mut game, owner);
    let rng = game.state.rng;
    let mut decline = game.clone();
    pass_pair(&mut decline);
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.state.rng, rng);
    assert_eq!(decline.object_view(hand).zone, Zone::Hand);
    assert_eq!(decline.object_view(library).zone, Zone::Library);

    open_search(&mut game, false, true, true);
    let mut from_hand = game.clone();
    let mut from_library = game.clone();
    act(&mut from_hand, Action::ChooseSearch { card: hand });
    act(&mut from_library, Action::ChooseSearch { card: library });
    assert_eq!(
        serde_json::to_value(from_hand.observe(owner.other())).unwrap(),
        serde_json::to_value(from_library.observe(owner.other())).unwrap()
    );
    act(&mut game, Action::FinishSearch);
    assert_ne!(game.state.rng, rng);
    assert_eq!(game.object_view(hand).zone, Zone::Hand);
    assert_eq!(game.object_view(library).zone, Zone::Library);
    assert!(game.observe(owner.other()).zone_reveals.is_empty());
}

#[test]
fn losing_or_blinking_the_source_still_allows_the_search_but_the_aura_stays_put() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Short Bow").unwrap(), &SEARCH)]);
    let owner = Player::P0;
    let mut game = scenario(owner);
    let hand = put(&mut game, owner, "Rune of Flight", Zone::Hand);
    let library = put(&mut game, owner, "Rune of Sustenance", Zone::Library);
    put(&mut game, owner, "Short Bow", Zone::Battlefield);
    let gear = enter_source(&mut game, owner);
    let original = game.object_ref(gear);
    for (answer, chosen, zone) in [
        ("Disenchant", hand, Zone::Hand),
        ("Planar Incision", library, Zone::Library),
    ] {
        let mut branch = game.clone();
        let spell = put(&mut branch, owner, answer, Zone::Hand);
        cast(&mut branch, spell, Some(Target::Card(gear)));
        pass_pair(&mut branch);
        assert_ne!(branch.object_ref(gear), original);
        if branch.on_battlefield(gear) {
            // The new Equipment gets its own trigger above the old one.
            assert_eq!(branch.state.stack.len(), 2);
            pass_pair(&mut branch);
            act(&mut branch, Action::ChooseOptional { accept: false });
        }
        let rng = branch.state.rng;
        open_search(&mut branch, false, true, true);
        let before = branch.object_ref(chosen);
        act(&mut branch, Action::ChooseSearch { card: chosen });
        finish_both_ways(&mut branch);
        assert_eq!(branch.object_ref(chosen), before);
        assert_eq!(branch.object_view(chosen).zone, zone);
        assert_ne!(branch.state.rng, rng);
        let public = branch.observe(owner.other());
        assert!(public.zone_reveals.is_empty());
        assert!(!public.objects.iter().any(|object| object.id == chosen));
        assert_eq!(branch.state.players[owner.index()].cards_drawn_this_turn, 0);
        assert!(branch.state.stack.is_empty());
    }
}

#[test]
fn a_stolen_source_accepts_a_nontargeted_rune_through_hexproof_but_protection_prevents_entry() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Short Bow").unwrap(), &SEARCH)]);
    let owner = Player::P0;
    let mut game = scenario(owner);
    let rune = put(&mut game, owner, "Rune of Flight", Zone::Graveyard);
    let gear = enter_source(&mut game, owner);
    let source = game.object_ref(gear);
    game.change_controller(source, owner.other());
    for keyword in [Keywords::HEXPROOF, Keywords::PROTECTION_BLUE] {
        let mut branch = game.clone();
        branch.grant_keyword_effects(&[gear], source, keyword);
        open_search(&mut branch, true, false, false);
        assert_eq!(branch.actor(), Some(owner));
        act(&mut branch, Action::ChooseSearch { card: rune });
        finish_both_ways(&mut branch);
        let entered = keyword == Keywords::HEXPROOF;
        assert_eq!(branch.on_battlefield(rune), entered);
        assert_eq!(
            branch.object_view(rune).attached_to,
            entered.then_some(source)
        );
        assert_eq!(branch.object_view(rune).controller, owner);
        settle(&mut branch);
        assert_eq!(
            branch.state.players[owner.index()].cards_drawn_this_turn,
            u64::from(entered)
        );
    }
}
