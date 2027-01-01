use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn exact_battlefield_search_uses_live_or_last_known_cost_counters() {
    const TUTOR: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility::tap(&[
            Instruction::SearchCreatureExactManaValueToBattlefield(
                AmountValue::SourceCounterQuantity(CounterKind::Verse),
            ),
        ])],
        extras: &CardExtras {
            activation_put_counters: &[(0, CounterKind::Verse, 1)],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &TUTOR)]);
    let p = Player::P1;
    for leave in [false, true] {
        let mut game = scenario(p);
        let source = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
        let [one, two, three] = ["Llanowar Elves", "Bear Cub", "Hill Giant"]
            .map(|name| put(&mut game, p, name, Zone::Library));
        let spell = put(&mut game, p, "Rampant Growth", Zone::Library);
        act(
            &mut game,
            Action::Activate {
                card: source,
                ability: 0,
                target: None,
                counter_payment: Counters::default(),
                payment: [0; 6],
            },
        );
        assert!(game.object_view(source).tapped);
        assert_eq!(game.counter_count(source, CounterKind::Verse), 1);
        game.add_counter(source, CounterKind::Verse, 1);
        if leave {
            game.move_object(source, Zone::Graveyard);
            game.move_object(source, Zone::Battlefield);
            game.add_counter(source, CounterKind::Verse, 3);
        }
        passes(&mut game);
        assert!(game.observe(p.other()).search_choice.is_none());
        for card in [one, three, spell] {
            reject(&mut game, Action::ChooseSearch { card });
        }
        let checkpoint = game.snapshot();
        act(&mut game, Action::FinishSearch);
        settle(&mut game);
        assert_eq!(game.object_view(two).zone, Zone::Library);
        game.restore(&checkpoint).unwrap();
        act(&mut game, Action::ChooseSearch { card: two });
        act(&mut game, Action::FinishSearch);
        settle(&mut game);
        assert!(game.on_battlefield(two) && !game.object_view(two).tapped);
        assert_eq!(game.object_view(two).controller, p);
    }
}

#[test]
fn a_followup_uses_only_the_actual_search_entrants() {
    const SEARCH: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::search(SearchSpec {
                    destination: SearchDestination::BattlefieldAndRemember,
                    ..SearchSpec::to_battlefield(SearchFilter::BasicLand, u64::MAX, false)
                }),
                Instruction::AnimateRememberedPermanents(AnimationSpec {
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((4, 4)),
                    keywords: Keywords::TRAMPLE,
                    ..AnimationSpec::PERMANENT
                }),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::from_name("Rampant Growth").unwrap(), &SEARCH)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let old = put(&mut game, p, "Forest", Zone::Battlefield);
    let spell = put(&mut game, p, "Rampant Growth", Zone::Hand);
    let lands = ["Island", "Swamp", "Mountain"].map(|n| put(&mut game, p, n, Zone::Library));
    let wrong = put(&mut game, p, "Evolving Wilds", Zone::Library);
    cast(&mut game, spell, None);
    passes(&mut game);
    reject(&mut game, Action::ChooseSearch { card: wrong });
    let mut none = game.clone();
    act(&mut none, Action::FinishSearch);
    settle(&mut none);
    assert!(!none.is_creature(old));
    for card in lands {
        act(&mut game, Action::ChooseSearch { card });
    }
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == Action::FinishSearch)
        .unwrap();
    let mut indexed = game.clone();
    let mut raw = game.clone();
    drop(game);
    with_prevented_zone_move(raw.object_ref(lands[1]), || {
        act(&mut raw, Action::FinishSearch);
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        assert_eq!(indexed.snapshot(), raw.snapshot());
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(indexed.snapshot(), checkpoint);
    });
    settle(&mut raw);
    assert!(!raw.is_creature(old));
    assert_eq!(raw.object_view(lands[1]).zone, Zone::Library);
    for (id, original_type) in [(lands[0], "Island"), (lands[2], "Mountain")] {
        let land = raw.object_view(id);
        assert_eq!(land.kinds, 3);
        assert!(land.has_subtype(original_type) && land.has_subtype("Elemental"));
        assert_eq!(stats(&raw, id), (4, 4));
        assert!(land.keywords.contains(Keywords::TRAMPLE));
        assert!(!land.keywords.contains(Keywords::HASTE));
        assert!(raw.state.objects[id as usize].summoning_sick);
        assert!(!land.tapped);
    }
    act(&mut indexed, Action::FinishSearch);
    settle(&mut indexed);
    assert_eq!(stats(&indexed, lands[1]), (4, 4));
    indexed.move_object(lands[1], Zone::Exile);
    indexed.move_object(lands[1], Zone::Battlefield);
    assert!(!indexed.is_creature(lands[1]));
}
