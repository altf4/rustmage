//! Private choices retain exact object or outside-slot identity through replay.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const OUTSIDE_WISH: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseNamedOutsideGameCard("Serra Angel")],
    }],
    ..CardRules::EMPTY
};
const LAND_LIMIT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(-5),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::MayDeployFromHandOrGraveyardAtMost {
            filter: SearchFilter::Any,
            maximum_mana_value: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
            counters: (CounterKind::PlusOne, 2),
        }],
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const COUNTERED_ENTRANT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    enters: InitialCounters {
        plus_one: 1,
        ..CardRules::EMPTY.enters
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::SourceCounters(CounterKind::PlusOne)),
        )],
    }],
    ..CardRules::EMPTY
};
const LIBRARY_ENTRY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 7,
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Kinds(1),
                optional: true,
                reveal: false,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(7),
            destination: LibraryPickDestination::BattlefieldWithCountersAtMost {
                maximum_mana_value: 3,
                counters: &[(CounterKind::PlusOne, 3)],
            },
            public: false,
            maximum_mana_value: None,
        })],
    ),
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: -1,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            optional: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn replay(game: &mut Game, action: Action) {
    let owner = game.actor().unwrap();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let revision = indexed.revision();
    let i = indexed
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    assert_eq!(
        indexed.apply_index(owner.other(), revision, i),
        Err(Error::WrongActor)
    );
    indexed.apply_index(owner, revision, i).unwrap();
    act(game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(
        indexed.apply_index(owner, revision, i),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
}

fn wish(p: Player, own: Vec<Card>, enemy: Vec<Card>) -> Game {
    let mut pools = [Vec::new(), Vec::new()];
    pools[p.index()] = own;
    pools[p.other().index()] = enemy;
    let configured = Game::new_with_outside(
        Config {
            decks: [vec![Card::Forest; 7], vec![Card::Forest; 7]],
            seed: 446,
            starting_player: p,
            deck_rules: DeckRules::Freeform,
        },
        OutsideGameConfig {
            mode: OutsideGameMode::CasualCollection,
            pools,
        },
    )
    .unwrap();
    let mut game = scenario(p);
    game.state.outside_game = configured.state.outside_game;
    let entrant = spawn(&mut game, p, Card::HillGiant, Zone::Hand);
    game.move_object(entrant, Zone::Battlefield);
    game.prepare_triggers();
    resolve_top(&mut game);
    assert_eq!(game.actor(), Some(p));
    game
}

#[test]
fn named_outside_choices_hide_presence_and_only_transfer_the_exact_owned_slot() {
    let angel = named("Serra Angel");
    let other = named("Savannah Lions");
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &OUTSIDE_WISH)]);
    for p in [Player::P0, Player::P1] {
        let mut matching = wish(p, vec![other, angel, angel], vec![angel]);
        let mut missing = wish(p, vec![other, other, other], vec![angel]);
        assert_eq!(
            serde_json::to_value(matching.observe(p.other())).unwrap(),
            serde_json::to_value(missing.observe(p.other())).unwrap()
        );
        assert!(
            matching
                .observe(p.other())
                .outside_choice
                .unwrap()
                .pool
                .is_none()
        );
        assert_eq!(
            matching
                .legal_actions()
                .into_iter()
                .filter_map(|action| match action {
                    Action::ChooseOutsideCard { index } => Some(index),
                    _ => None,
                })
                .collect::<Vec<_>>(),
            [1, 2]
        );
        reject(&mut matching, Action::ChooseOutsideCard { index: 0 });
        reject(&mut matching, Action::ChooseOutsideCard { index: 3 });
        reject(
            &mut matching,
            Action::ChooseOutsideBasic { card: Card::Forest },
        );
        reject(&mut missing, Action::ChooseOutsideCard { index: 1 });
        let mut declined = matching.clone();
        replay(&mut declined, Action::DeclineOutsideCards);
        let before = declined.observe(p);
        assert_eq!(
            before.owned_outside.unwrap()[p.index()],
            Some(vec![other, angel, angel])
        );

        let mut controlled = matching.clone();
        controlled.schedule_player_control(p, p.other(), false);
        controlled.begin_player_control_turn();
        assert_eq!(controlled.actor(), Some(p.other()));
        reject(&mut controlled, Action::ChooseOutsideCard { index: 1 });

        replay(&mut matching, Action::ChooseOutsideCard { index: 2 });
        let revealed = matching.observe(p.other());
        assert_eq!(revealed.known_hand.len(), 1);
        let from_outside = matching.object_view(revealed.known_hand[0].card);
        assert_eq!(
            (from_outside.card, from_outside.owner, from_outside.zone),
            (angel, p, Zone::Hand)
        );
        assert_eq!(
            matching.observe(p).owned_outside.unwrap()[p.index()],
            Some(vec![other, angel])
        );
        assert_eq!(
            matching.observe(p.other()).owned_outside.unwrap()[p.other().index()],
            Some(vec![angel])
        );
    }
}

fn begin_land_limited_deploy(game: &mut Game, walker: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: walker,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
    assert_eq!(game.state.stack.len(), 1);
}

#[test]
fn land_limited_deploy_samples_on_resolution_and_places_counters_before_entry_triggers() {
    let walker = named("Nissa, Ascended Animist");
    let _rules = fixture_rules::activate(&[
        (walker, &LAND_LIMIT),
        (Card::GrizzlyBears, &COUNTERED_ENTRANT),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let walker = spawn(&mut game, p, walker, Zone::Battlefield);
        game.add_counter(walker, CounterKind::Loyalty, 6);
        let removed = spawn(&mut game, p, Card::Forest, Zone::Battlefield);
        spawn(&mut game, p, Card::Forest, Zone::Battlefield);
        let borrowed = spawn(&mut game, p.other(), Card::Forest, Zone::Battlefield);
        game.record_control(game.object_ref(borrowed), p, None);
        spawn(&mut game, p.other(), Card::Forest, Zone::Battlefield);
        let hand = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
        let graveyard = spawn(&mut game, p, Card::GrizzlyBears, Zone::Graveyard);
        let expensive = put(&mut game, p, "Silverback Elder", Zone::Hand);
        let cutoff = put(&mut game, p, "Inspiring Overseer", Zone::Hand);
        let noncreature = put(&mut game, p, "Opt", Zone::Hand);
        let foreign = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Graveyard);
        let exiled = spawn(&mut game, p, Card::GrizzlyBears, Zone::Exile);

        begin_land_limited_deploy(&mut game, walker);
        game.move_object(removed, Zone::Graveyard);
        resolve_top(&mut game);
        let visible = game.observe(p).effect_choice.unwrap();
        assert_eq!(
            visible.candidates,
            [game.object_ref(hand), game.object_ref(graveyard)]
        );
        assert_eq!(
            game.observe(p.other()).effect_choice.unwrap().candidates,
            [game.object_ref(graveyard)]
        );
        for bad in [expensive, cutoff, noncreature, foreign, exiled] {
            let object = game.object_ref(bad);
            reject(&mut game, Action::ChooseEffectObject { object });
        }
        for (from, other) in [(hand, graveyard), (graveyard, hand)] {
            let mut selected = game.clone();
            let object = selected.object_ref(from);
            replay(&mut selected, Action::ChooseEffectObject { object });
            assert!(selected.on_battlefield(from) && !selected.on_battlefield(other));
            assert_eq!(selected.counter_count(from, CounterKind::PlusOne), 3);
            assert_eq!(selected.state.stack.len(), 1);
            settle(&mut selected);
            assert_eq!(
                selected.observe(p).players[p.index()].life,
                STARTING_LIFE + 3
            );
        }
    }
}

#[test]
fn no_public_view_can_distinguish_a_matching_hand_from_a_private_miss() {
    let definition = named("Nissa, Ascended Animist");
    let _rules = fixture_rules::activate(&[(definition, &LAND_LIMIT)]);
    let p = Player::P0;
    let prepare = |card| {
        let mut game = scenario(p);
        let walker = spawn(&mut game, p, definition, Zone::Battlefield);
        game.add_counter(walker, CounterKind::Loyalty, 6);
        spawn(&mut game, p, Card::Forest, Zone::Battlefield);
        spawn(&mut game, p, Card::Forest, Zone::Battlefield);
        spawn(&mut game, p, card, Zone::Hand);
        begin_land_limited_deploy(&mut game, walker);
        resolve_top(&mut game);
        game
    };
    let mut matching = prepare(Card::GrizzlyBears);
    let mut missing = prepare(named("Opt"));
    assert_eq!(
        serde_json::to_value(matching.observe(p.other())).unwrap(),
        serde_json::to_value(missing.observe(p.other())).unwrap()
    );
    assert_eq!(
        matching.observe(p).effect_choice.unwrap().candidates.len(),
        1
    );
    assert!(
        missing
            .observe(p)
            .effect_choice
            .unwrap()
            .candidates
            .is_empty()
    );
    replay(&mut matching, Action::ChooseOptional { accept: false });
    replay(&mut missing, Action::ChooseOptional { accept: false });
    assert_eq!(
        serde_json::to_value(matching.observe(p.other())).unwrap(),
        serde_json::to_value(missing.observe(p.other())).unwrap()
    );
}

#[test]
fn the_top_seven_choice_samples_the_creatures_library_value_before_its_entry_copy() {
    let spell = named("Divination");
    let _rules = fixture_rules::activate(&[(spell, &LIBRARY_ENTRY), (Card::GrizzlyBears, &COPY)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let high_model = put(&mut game, p, "Silverback Elder", Zone::Battlefield);
    let eighth = put(&mut game, p, "Bear Cub", Zone::Library);
    let cheap = spawn(&mut game, p, Card::GrizzlyBears, Zone::Library);
    let expensive = put(&mut game, p, "Hill Giant", Zone::Library);
    let ineligible = put(&mut game, p, "Opt", Zone::Library);
    for _ in 0..4 {
        spawn(&mut game, p, Card::Forest, Zone::Library);
    }
    let spell = spawn(&mut game, p, spell, Zone::Hand);
    cast(&mut game, spell, None);
    resolve_top(&mut game);
    let view = game.observe(p).library_selection.unwrap();
    assert_eq!(view.remaining.len(), 7);
    let opponent = game.observe(p.other()).library_selection;
    assert!(opponent.is_none_or(|view| view.remaining.is_empty()));
    for card in [eighth, ineligible] {
        reject(&mut game, Action::SelectLibrary { card });
    }
    let mut decline = game.clone();
    replay(&mut decline, Action::FinishLibrarySelection);
    assert_eq!(
        decline.state.players[p.index()].library.last(),
        Some(&eighth)
    );

    let mut high = game.clone();
    replay(&mut high, Action::SelectLibrary { card: expensive });
    if high
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        replay(&mut high, Action::FinishLibrarySelection);
    }
    assert!(high.on_battlefield(expensive));
    assert_eq!(high.counter_count(expensive, CounterKind::PlusOne), 0);
    assert_eq!(high.state.players[p.index()].library.last(), Some(&eighth));

    replay(&mut game, Action::SelectLibrary { card: cheap });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        replay(&mut game, Action::FinishLibrarySelection);
    }
    let object = Some(game.object_ref(high_model));
    replay(&mut game, Action::ChooseEntryCopy { object });
    settle(&mut game);
    assert_eq!(
        game.object_view(cheap).card,
        game.object_view(high_model).card
    );
    assert_eq!(game.object_mana_value(cheap), 5);
    assert_eq!(game.counter_count(cheap, CounterKind::PlusOne), 3);
    assert_eq!(game.state.players[p.index()].library.last(), Some(&eighth));
}
