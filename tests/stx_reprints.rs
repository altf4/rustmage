use crate::support::{act, cast, choose, pay, put, reject, scenario, settle};
use rustmage::{Action, Card, CardId, Game, Keywords, LibraryDestination, Player, Target, Zone};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn through_turn(g: &mut Game, p: Player) {
    for _ in 0..90 {
        if g.observe(p).step == rustmage::Step::Main1 && g.observe(p).active == p {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
                    | Action::Discard { .. }
            )
        });
    }
    panic!("new main phase did not arrive");
}

fn choose_search(g: &mut Game, selected: CardId) {
    act(g, Action::ChooseSearch { card: selected });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(g, Action::FinishSearch);
    }
    settle(g);
}

#[test]
fn each_of_the_five_inherited_basic_prints_produces_only_its_own_mana_and_taps() {
    let p = Player::P1;
    for (index, name) in ["Plains", "Island", "Swamp", "Mountain", "Forest"]
        .into_iter()
        .enumerate()
    {
        let mut game = scenario(p);
        let card = put(&mut game, p, name, Zone::Hand);
        assert_eq!(
            game.object_view(card).card,
            Card::from_catalogue_id(index as u16)
        );
        act(&mut game, Action::PlayLand { card });
        let before = game.observe(p).players[p.index()].mana;
        let mut expected = before;
        expected[index] += 1;
        act(&mut game, Action::TapMana { card });
        let view = game.observe(p);
        assert_eq!(view.players[p.index()].mana, expected, "{name}");
        assert!(game.object_view(card).tapped);
        reject(&mut game, Action::TapMana { card });
    }
}

#[test]
fn the_befuddler_can_flash_in_and_weakens_only_a_creature_controlled_by_its_opponent() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(q);
    let source = put(&mut game, p, "Burrog Befuddler", Zone::Hand);
    let theirs = put(&mut game, q, "Hill Giant", Zone::Battlefield);
    let ours = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    act(&mut game, Action::Pass);
    cast(&mut game, source, None);
    passes(&mut game);
    reject(&mut game, target(ours));
    act(&mut game, target(theirs));
    settle(&mut game);
    let body = game.object_view(source);
    assert_eq!(
        (body.card, body.power, body.toughness),
        (Card::from_catalogue_id(598), 2, 1)
    );
    assert!(body.keywords.contains(Keywords::FLASH));
    assert_eq!(
        (
            game.object_view(theirs).power,
            game.object_view(theirs).toughness
        ),
        (2, 3)
    );
    through_turn(&mut game, p);
    assert_eq!(game.object_view(theirs).power, 3);
}

#[test]
fn curate_surveils_in_private_and_draws_from_the_new_top() {
    let p = Player::P0;
    let mut root = scenario(p);
    let bottom = put(&mut root, p, "Plains", Zone::Library);
    let first = put(&mut root, p, "Hill Giant", Zone::Library);
    let last = put(&mut root, p, "Swamp", Zone::Library);
    let spell = put(&mut root, p, "Curate", Zone::Hand);
    assert_eq!(root.object_view(spell).card, Card::from_catalogue_id(6730));
    cast(&mut root, spell, None);
    passes(&mut root);
    let own = root.observe(p).library_choice.unwrap();
    assert!(own.surveil);
    assert_eq!(
        own.remaining.iter().map(|card| card.id).collect::<Vec<_>>(),
        [last, first]
    );
    assert!(root.observe(p.other()).library_choice.is_none());
    for keep_one in [false, true] {
        let mut game = root.clone();
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: last,
                destination: LibraryDestination::Graveyard,
            },
        );
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: first,
                destination: if keep_one {
                    LibraryDestination::Top
                } else {
                    LibraryDestination::Graveyard
                },
            },
        );
        settle(&mut game);
        assert_eq!(game.object_view(last).zone, Zone::Graveyard);
        assert_eq!(
            game.object_view(if keep_one { first } else { bottom }).zone,
            Zone::Hand
        );
        assert_eq!(game.observe(p).players[p.index()].cards_drawn_this_turn, 1);
    }
}

#[test]
fn the_guide_can_decline_or_reveal_a_basic_and_put_it_on_top_after_searching() {
    let p = Player::P0;
    let mut root = scenario(p);
    let subject = put(&mut root, p, "Campus Guide", Zone::Hand);
    let chosen = put(&mut root, p, "Plains", Zone::Library);
    let nonbasic = put(&mut root, p, "Sacred Foundry", Zone::Library);
    let original_top = put(&mut root, p, "Swamp", Zone::Library);
    let draw = put(&mut root, p, "Divination", Zone::Hand);
    assert_eq!(root.object_view(subject).card, Card::from_catalogue_id(629));
    cast(&mut root, subject, None);
    for _ in 0..8 {
        if root
            .legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
        {
            break;
        }
        act(&mut root, Action::Pass);
    }
    let mut decline = root.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    cast(&mut decline, draw, None);
    settle(&mut decline);
    assert_eq!(decline.object_view(original_top).zone, Zone::Hand);
    act(&mut root, Action::ChooseOptional { accept: true });
    reject(&mut root, Action::ChooseSearch { card: nonbasic });
    choose_search(&mut root, chosen);
    assert_eq!(root.state.players[p.index()].library.last(), Some(&chosen));
    assert!(!root.object_view(subject).tapped);
    cast(&mut root, draw, None);
    settle(&mut root);
    assert_eq!(root.object_view(chosen).zone, Zone::Hand);
}

#[test]
fn brew_requires_the_casters_sacrifice_to_recover_another_permanent_and_each_player_chooses() {
    let p = Player::P1;
    let q = p.other();
    let mut root = scenario(p);
    let spell = put(&mut root, p, "Deadly Brew", Zone::Hand);
    let other_dead = put(&mut root, p, "Forest", Zone::Graveyard);
    let enemy = put(&mut root, q, "Goblin Piker", Zone::Battlefield);
    let spare = put(&mut root, q, "Hill Giant", Zone::Battlefield);
    assert_eq!(root.object_view(spell).card, Card::from_catalogue_id(994));
    for ours in [false, true] {
        let mut game = root.clone();
        let sacrifice = ours.then(|| put(&mut game, p, "Grizzly Bears", Zone::Battlefield));
        cast(&mut game, spell, None);
        passes(&mut game);
        if let Some(id) = sacrifice {
            let object = game.object_ref(id);
            assert_eq!(game.actor(), Some(p));
            act(&mut game, Action::Sacrifice { object });
        }
        let object = game.object_ref(enemy);
        assert_eq!(game.actor(), Some(q));
        act(&mut game, Action::Sacrifice { object });
        if let Some(id) = sacrifice {
            let wrong = game.object_ref(id);
            reject(
                &mut game,
                Action::RecoverMilled {
                    object: Some(wrong),
                },
            );
            let mut declined = game.clone();
            act(&mut declined, Action::RecoverMilled { object: None });
            settle(&mut declined);
            assert_eq!(declined.object_view(other_dead).zone, Zone::Graveyard);
            let selected = game.object_ref(other_dead);
            act(
                &mut game,
                Action::RecoverMilled {
                    object: Some(selected),
                },
            );
        }
        settle(&mut game);
        assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
        assert_eq!(game.object_view(spare).zone, Zone::Battlefield);
        assert_eq!(
            game.object_view(other_dead).zone,
            if ours { Zone::Hand } else { Zone::Graveyard }
        );
    }
}

#[test]
fn all_three_hybrid_payments_copy_the_next_qualifying_spell_once_with_independent_targets() {
    let p = Player::P0;
    let q = p.other();
    for (blue, red) in [(0, 2), (1, 1), (2, 0)] {
        let mut game = scenario(p);
        let exemplar = put(&mut game, p, "Teach by Example", Zone::Hand);
        let first = put(&mut game, p, "Shock", Zone::Hand);
        let later = put(&mut game, p, "Shock", Zone::Hand);
        let between = put(&mut game, p, "Grizzly Bears", Zone::Hand);
        assert_eq!(
            game.object_view(exemplar).card,
            Card::from_catalogue_id(4348)
        );
        act(&mut game, Action::AnnounceCast { card: exemplar });
        let payment = [0, blue, 0, red, 0, 0];
        let cost = game
            .observe(p)
            .cost_choices
            .iter()
            .find(|option| option.cost.colored == payment && option.cost.generic == 0)
            .expect("the selected hybrid combination is available")
            .index;
        act(&mut game, Action::ChooseSpellCost { cost });
        reject(
            &mut game,
            Action::PayCosts {
                payment: [1, 0, 0, 0, 1, 0],
            },
        );
        act(&mut game, Action::PayCosts { payment });
        settle(&mut game);
        cast(&mut game, between, None);
        settle(&mut game);
        cast(&mut game, first, Some(Target::Player(q)));
        passes(&mut game);
        act(
            &mut game,
            Action::SetStackTarget {
                index: 0,
                target: Target::Player(p),
            },
        );
        act(&mut game, Action::FinishStackTargets);
        settle(&mut game);
        cast(&mut game, later, Some(Target::Player(q)));
        settle(&mut game);
        let view = game.observe(p);
        assert_eq!(
            (view.players[p.index()].life, view.players[q.index()].life),
            (18, 16)
        );
    }
}

#[test]
fn the_deck_card_and_the_researchers_prepared_copy_share_a_name_and_resolve_independently() {
    let p = Player::P1;
    let q = p.other();
    let physical = Card::from_name("Secret Rendezvous").unwrap();
    let inset = Card::from_name("@prepare/joined_researchers_secret_rendezvous").unwrap();
    assert_eq!(physical, Card::from_catalogue_id(8722));
    assert_eq!(inset, Card::from_catalogue_id(5369));
    assert_eq!(physical.name(), inset.name());
    assert_ne!(physical.info().oracle_id, inset.info().oracle_id);
    let mut game = scenario(p);
    let school = put(&mut game, p, "Joined Researchers", Zone::Hand);
    let original = put(&mut game, p, "Secret Rendezvous", Zone::Hand);
    put(&mut game, q, "Island", Zone::Hand);
    put(&mut game, q, "Mountain", Zone::Hand);
    for _ in 0..4 {
        put(&mut game, p, "Plains", Zone::Battlefield);
    }
    for _ in 0..4 {
        put(&mut game, p, "Island", Zone::Library);
        put(&mut game, q, "Island", Zone::Library);
    }
    cast(&mut game, school, None);
    settle(&mut game);
    assert!(
        game.object_view(school)
            .keywords
            .contains(Keywords::FIRST_STRIKE)
    );
    cast(&mut game, original, Some(Target::Player(q)));
    settle(&mut game);
    assert_eq!(game.object_view(original).zone, Zone::Graveyard);
    assert!(game.observe(p).preparations.is_empty());
    through_turn(&mut game, q);
    through_turn(&mut game, p);
    assert!(game.object_view(school).prepared);
    let prepared = game.observe(q).preparations[0];
    assert_eq!(prepared.permanent, game.object_ref(school));
    let copy = prepared.spell_copy.card;
    assert_ne!(copy, original);
    assert_eq!(game.object_view(copy).card, inset);
    assert_eq!(game.object_view(copy).zone, Zone::Exile);
    let old_hand = game.observe(p).players.map(|v| v.hand_count);
    act(&mut game, Action::AnnounceExile { card: copy });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(q),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    for id in game
        .observe(p)
        .objects
        .into_iter()
        .filter(|o| o.owner == p && o.zone == Zone::Battlefield && o.name == "Plains")
        .take(3)
        .map(|o| o.id)
        .collect::<Vec<_>>()
    {
        act(&mut game, Action::TapMana { card: id });
    }
    pay(&mut game);
    assert_eq!(
        game.observe(p).stack.last().unwrap().source().unwrap().card,
        inset
    );
    settle(&mut game);
    let observed = game.observe(q);
    assert!(observed.preparations.is_empty());
    assert!(!game.object_view(school).prepared);
    for who in [p, q] {
        assert_eq!(
            observed.players[who.index()].hand_count,
            old_hand[who.index()] + 3
        );
    }
    assert_eq!(game.object_view(original).zone, Zone::Graveyard);
}
