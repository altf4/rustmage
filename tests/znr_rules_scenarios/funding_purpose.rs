//! A player can remove a live cost prohibition with mana before announcing.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CREATURE_LANDS: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::ControlledNontokenCreaturesGainLandType(BasicLandType::Forest),
        ],
    }],
    ..CardRules::EMPTY
};
const PROHIBITION: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantPayLifeOrSacrificeNonlandsForSpellsOrAbilities],
    }],
    ..CardRules::EMPTY
};

fn sacrifice(game: &Game, card: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    }
}

#[test]
fn joint_type_checks_respect_equal_and_last_possible_timestamps() {
    use characteristic_layers::CardTypeChange::{Add, Remove, Set};
    let changes = [
        (2, Set(16)),
        (4, Add(1)),
        (4, Remove(1)),
        (7, Add(128)),
        (9, Add(1)),
        (u64::MAX, Remove(1)),
    ];
    let questions = [u64::MAX, 7, 4, 0, 2, 9, 1, 3, 4];
    // Before time 4, an effect can start at the first change at time 4.
    // At time 4 itself, both changes have already applied.
    let times =
        |mask| characteristic_layers::first_type_times(1, &changes, mask, questions.into_iter()).1;
    Game::take_type_reads();
    assert_eq!(
        times(1),
        [
            None,
            Some(9),
            Some(9),
            Some(0),
            Some(4),
            Some(9),
            Some(1),
            Some(4),
            Some(9)
        ]
    );
    let visits = Game::take_type_reads();
    assert_eq!(
        times(1 | 128),
        [
            Some(u64::MAX),
            Some(7),
            Some(7),
            Some(0),
            Some(4),
            Some(9),
            Some(1),
            Some(4),
            Some(7)
        ]
    );
    assert!(
        visits <= changes.len(),
        "{visits} changes examined for a {}-event history",
        changes.len()
    );
}
#[test]
fn forest_grants_share_one_history_before_and_after_animation() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &CREATURE_LANDS)]);
    let p = Player::P0;
    for n in [8, 32] {
        let mut g = scenario(p);
        let host = put(&mut g, p, "Transmogrant Altar", Zone::Battlefield);
        for _ in 0..n {
            spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
        }
        assert!(!g.has_subtype(host, "Forest"));
        let before = g.snapshot();
        for _ in 0..n {
            g.change_object_form(
                g.object_ref(host),
                AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: Some((2, 2)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
                characteristic_layers::AnimationTypeMode::AddCreature,
            );
        }
        let first = g.state.roles.as_ref().unwrap().animations[0].timestamp;
        let mut expected = vec![first; n];
        for _ in 0..n {
            let provider = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
            let row = g
                .state
                .roles
                .as_ref()
                .unwrap()
                .ability_timestamps
                .iter()
                .find(|r| r.source.card == provider)
                .unwrap();
            expected.push(row.timestamp);
        }
        Game::take_type_reads();
        let events = ability_evaluation::during_visit(&g, || {
            characteristic_layers::land_kind_events(&g, host)
        });
        let checks = Game::take_type_reads();
        let received: Vec<_> = events
            .iter()
            .filter_map(|&(time, change)| {
                matches!(
                    change,
                    characteristic_layers::LandKindEvent::AddSubtype(BasicLandType::Forest)
                )
                .then_some(time)
            })
            .collect();
        assert_eq!(received, expected);
        assert!(g.has_subtype(host, "Forest"));
        g.state.players[0].mana = [0; 6];
        act(&mut g, Action::TapMana { card: host });
        assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 1, 0]);
        g.restore(&before).unwrap();
        assert!(!g.has_subtype(host, "Forest"));
        reject(&mut g, Action::TapMana { card: host });
        assert!(
            checks <= 10 * n,
            "{checks} type history and provider reads for {n} animations and {} sources",
            2 * n
        );
    }
}
#[test]
fn the_reserved_artifact_can_be_paid_after_mana_removes_the_prohibition() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &CREATURE_LANDS),
        (Card::HillGiant, &PROHIBITION),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    let enabler = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let prohibition = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let other_creature = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let altar = put(&mut game, p, "Transmogrant Altar", Zone::Battlefield);
    let spell = put(&mut game, p, "Splitting the Powerstone", Zone::Hand);
    game.state.players[p.index()].mana = [0, 1, 1, 0, 0, 0];
    assert_ne!(game.object_view(prohibition).kinds & 2, 0);
    assert_eq!(game.object_view(altar).kinds & 2, 0);
    let announce = Action::AnnounceCast { card: spell };

    let mut still_prohibited = game.clone();
    still_prohibited.move_object(enabler, Zone::Exile);
    still_prohibited.state.players[p.index()].mana[5] = 3;
    reject(&mut still_prohibited, announce.clone());
    assert!(still_prohibited.on_battlefield(prohibition));
    assert!(still_prohibited.on_battlefield(altar));

    reject(&mut game, announce.clone());
    assert!(game.on_battlefield(prohibition));
    act(
        &mut game,
        Action::AnnounceMana {
            card: altar,
            ability: 0,
            counter_payment: Counters::default(),
            production: [0, 0, 0, 0, 0, 3],
        },
    );
    let wrong = sacrifice(&game, other_creature);
    let mut other = game.clone();
    act(&mut other, wrong);
    pay(&mut other);
    reject(&mut other, announce.clone());
    let release = sacrifice(&game, prohibition);
    let checkpoint = game.snapshot();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| action == &release)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(p, revision, index).unwrap();
    act(&mut game, release.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(
        indexed.apply_index(p, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, release);
    for branch in [&mut game, &mut indexed] {
        pay(branch);
        assert_eq!(branch.object_view(prohibition).zone, Zone::Graveyard);
        assert!(branch.on_battlefield(altar) && branch.object_view(altar).tapped);
        assert_eq!(branch.state.players[p.index()].mana, [0, 1, 0, 0, 0, 3]);
        act(branch, announce.clone());
        let reserve = sacrifice(branch, altar);
        act(branch, reserve);
        pay(branch);
        assert_eq!(branch.object_view(altar).zone, Zone::Graveyard);
        assert_eq!(branch.object_view(spell).zone, Zone::Stack);
        assert_eq!(branch.state.players[p.index()].mana, [0, 0, 0, 0, 0, 1]);
        settle(branch);
        assert_eq!(branch.object_view(spell).zone, Zone::Graveyard);
    }
    assert_eq!(game.snapshot(), indexed.snapshot());
}

#[test]
fn an_activation_can_fund_its_own_sacrifice_after_the_prohibition_leaves() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &CREATURE_LANDS),
        (Card::HillGiant, &PROHIBITION),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let enabler = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let prohibition = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let altar = put(&mut game, p, "Transmogrant Altar", Zone::Battlefield);
    let map = put(&mut game, p, "Expedition Map", Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
    let announce = Action::AnnounceActivate {
        card: map,
        ability: 0,
        counter_payment: Counters::default(),
    };
    assert_ne!(game.object_view(prohibition).kinds & 2, 0);
    assert_eq!(game.object_view(map).kinds & 2, 0);

    let mut prefunded = game.clone();
    prefunded.state.players[p.index()].mana[5] = 2;
    reject(
        &mut prefunded,
        Action::Activate {
            card: map,
            ability: 0,
            target: None,
            payment: [0, 0, 0, 0, 0, 2],
            counter_payment: Counters::default(),
        },
    );
    reject(&mut prefunded, announce.clone());
    assert!(prefunded.on_battlefield(map));

    let mut no_removal = game.clone();
    no_removal.move_object(enabler, Zone::Exile);
    no_removal.state.players[p.index()].mana[5] = 2;
    reject(&mut no_removal, announce.clone());

    reject(&mut game, announce.clone());
    act(
        &mut game,
        Action::AnnounceMana {
            card: altar,
            ability: 0,
            counter_payment: Counters::default(),
            production: [0, 0, 0, 0, 0, 3],
        },
    );
    let release = sacrifice(&game, prohibition);
    act(&mut game, release);
    pay(&mut game);
    assert_eq!(game.object_view(prohibition).zone, Zone::Graveyard);
    assert!(!game.object_view(map).tapped);
    let before = game.snapshot();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| action == &announce)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(p, revision, index).unwrap();
    act(&mut game, announce.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(
        indexed.apply_index(p, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, announce);

    for branch in [&mut game, &mut indexed] {
        pay(branch);
        assert_eq!(branch.object_view(map).zone, Zone::Graveyard);
        assert_eq!(branch.state.players[p.index()].mana, [0, 0, 0, 0, 0, 1]);
        assert_eq!(branch.state.stack.last().unwrap().source.unwrap().id, map);
    }
    assert_eq!(game.snapshot(), indexed.snapshot());
}

#[test]
fn a_borrowed_activation_checks_sacrifice_permission_on_its_recipient() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &CREATURE_LANDS),
        (Card::HillGiant, &PROHIBITION),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let prohibition = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let recipient = spawn(&mut game, p, Card::DrakeToken, Zone::Battlefield);
    let altar = put(&mut game, p, "Transmogrant Altar", Zone::Battlefield);
    let cauldron = put(&mut game, p, "Agatha's Soul Cauldron", Zone::Battlefield);
    let donor = put(&mut game, p, "Haywire Mite", Zone::Graveyard);
    let artifact = put(&mut game, p.other(), "Short Bow", Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
    act(
        &mut game,
        Action::AnnounceActivate {
            card: cauldron,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(donor),
        },
    );
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);
    assert_eq!(game.object_view(recipient).kinds & 2, 0);

    let borrow = Action::AnnounceBorrowedAbility {
        card: recipient,
        exiled: game.object_ref(donor),
        ability: 0,
        counter_payment: Counters::default(),
    };
    let mut no_removal = game.clone();
    no_removal.state.objects[altar as usize].tapped = true;
    reject(&mut no_removal, borrow.clone());
    reject(&mut game, borrow.clone());
    act(
        &mut game,
        Action::AnnounceMana {
            card: altar,
            ability: 0,
            counter_payment: Counters::default(),
            production: [0, 0, 0, 0, 0, 3],
        },
    );
    let release = sacrifice(&game, prohibition);
    act(&mut game, release);
    pay(&mut game);
    act(&mut game, borrow);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(artifact),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(prohibition).zone, Zone::Graveyard);
    assert!(!game.on_battlefield(recipient));
    assert_eq!(game.object_view(artifact).zone, Zone::Exile);
    assert_eq!(game.object_view(donor).zone, Zone::Exile);
}

const EQUIPPED_WARRIOR_KEYWORDS: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledEquippedSubtypeKeywords {
            subtype: "Warrior",
            keywords: Keywords::DOUBLE_STRIKE,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn the_equipped_subtype_grant_tracks_the_recipient_and_live_attachments() {
    use rustmage_core::engine::funding::{FundingGoal, FundingState};

    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EQUIPPED_WARRIOR_KEYWORDS)]);
    let p = Player::P0;
    let mut game = scenario(p);
    spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let warrior = put(&mut game, p, "Battershield Warrior", Zone::Battlefield);
    let unequipped = put(&mut game, p, "Battershield Warrior", Zone::Battlefield);
    let opponent = put(
        &mut game,
        p.other(),
        "Battershield Warrior",
        Zone::Battlefield,
    );
    let bear = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let foreign_boots = put(&mut game, p.other(), "Swiftfoot Boots", Zone::Battlefield);
    let boots = put(&mut game, p, "Swiftfoot Boots", Zone::Battlefield);
    let bow = put(&mut game, p, "Short Bow", Zone::Battlefield);
    for (equipment, recipient) in [(foreign_boots, warrior), (boots, opponent), (bow, bear)] {
        assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(recipient)));
    }
    let recipients = [warrior, unequipped, opponent, bear];
    let actual =
        |game: &Game| recipients.map(|id| game.keywords(id).contains(Keywords::DOUBLE_STRIKE));
    assert_eq!(actual(&game), [true, false, false, false]);

    let aura = put(&mut game, p, "Arachnoform", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(bear)));
    settle(&mut game);
    assert!(game.has_subtype(bear, "Warrior"));
    assert_eq!(actual(&game), [true, false, false, true]);

    let departures = vec![
        game.entry_move(aura, Zone::Exile, false),
        game.entry_move(foreign_boots, Zone::Exile, false),
    ];
    let goal = FundingGoal {
        actor: p,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let funding = FundingState::from_game(&game, &goal);
    let read_projection = |world: &FundingState<'_>| {
        let query = characteristic_query::CharacteristicQuery::in_world(world);
        recipients.map(|id| query.keywords(id).contains(Keywords::DOUBLE_STRIKE))
    };
    assert_eq!(read_projection(&funding), actual(&game));
    let mut projected = None;
    funding.after_entries(departures.clone(), &[], &mut |world| {
        projected = Some(read_projection(world));
        true
    });
    game.stage_entries(departures, None);
    game.advance_entries();
    assert_eq!(projected, Some([false; 4]));
    assert_eq!(actual(&game), [false; 4]);
}
