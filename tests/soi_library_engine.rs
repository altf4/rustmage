//! Public library partitions, known top choices and exact graveyard selections.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn branch(g: &mut Game, action: Action) {
    let start = g.snapshot();
    let actor = g.actor().unwrap();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut child = g.clone();
    child.apply_index(actor, g.revision(), index).unwrap();
    act(g, action.clone());
    assert_eq!(child.snapshot(), g.snapshot());
    child.restore(&start).unwrap();
    act(&mut child, action);
    assert_eq!(child.snapshot(), g.snapshot());
}

#[test]
fn controller_can_split_a_public_basic_land_search_without_disclosing_other_cards() {
    const SEARCH: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::search(SearchSpec {
                filter: SearchFilter::BasicLand,
                maximum: 2,
                destination: SearchDestination::ControllerChosenHandRestGraveyard,
                tapped: false,
                reveal: true,
            })],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::Shock, &SEARCH)]);
    for p in [Player::P0, Player::P1] {
        for n in [2, 1, 0] {
            let mut g = scenario(p);
            let lands = ["Mountain", "Island"].map(|name| put(&mut g, p, name, Zone::Library));
            let other = put(&mut g, p, "Grizzly Bears", Zone::Library);
            let spell = put(&mut g, p, "Shock", Zone::Hand);
            cast(&mut g, spell, None);
            pass_pair(&mut g);
            reject(&mut g, Action::ChooseSearch { card: other });
            for &card in &lands[..n] {
                act(&mut g, Action::ChooseSearch { card });
                let view = g.observe(p.other());
                assert!(
                    view.zone_reveals.is_empty()
                        && view.search_choice.is_none()
                        && view.search_distribution.is_none()
                );
            }
            let mut expected = g.state.players[p.index()]
                .library
                .iter()
                .copied()
                .filter(|id| !lands[..n].contains(id))
                .collect::<Vec<_>>();
            let mut rng = g.state.rng;
            rng.shuffle(&mut expected);
            act(&mut g, Action::FinishSearch);
            if n == 2 {
                assert_eq!(g.actor(), Some(p));
                for seat in [p, p.other()] {
                    let view = g.observe(seat);
                    assert_eq!(view.zone_reveals.len(), 2);
                    let info = view.search_distribution.unwrap();
                    assert_eq!(info.player, p);
                    assert_eq!(
                        info.candidates.iter().map(|c| c.id).collect::<Vec<_>>(),
                        lands
                    );
                }
                let object = g.object_ref(other);
                reject(&mut g, Action::ChooseSearchHand { object });
                let object = g.object_ref(lands[1]);
                branch(&mut g, Action::ChooseSearchHand { object });
                assert_eq!(g.object_view(lands[0]).zone, Zone::Graveyard);
            }
            settle(&mut g);
            if n != 0 {
                let id = lands[n - 1];
                assert_eq!(g.object_view(id).zone, Zone::Hand);
                assert!(g.observe(p.other()).known_hand.contains(&g.object_ref(id)));
            }
            assert_eq!(g.state.players[p.index()].library.as_slice(), expected);
            assert_eq!(g.state.rng, rng);
        }
    }
}

#[test]
fn public_piles_reveal_x_plus_one_before_partition_and_can_leave_a_pile_empty() {
    const PILES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::PartitionRevealedLibraryPiles(
                AmountValue::Sum(&[AmountValue::ChosenX, AmountValue::Fixed(1)]),
            )],
        ),
        extras: &CardExtras {
            x_symbols: 1,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Mind Spring").unwrap();
    let _scope = fixture_rules::activate(&[(spell, &PILES)]);
    for (x, expected) in [(0, 1), (2, 3), (12, 8)] {
        let p = Player::P1;
        let mut g = scenario(p);
        let card = spawn(&mut g, p, spell, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::ChooseX { value: x });
        pay(&mut g);
        pass_pair(&mut g);
        let ids: Vec<_> = g.state.players[p.index()]
            .library
            .iter()
            .rev()
            .copied()
            .take(expected)
            .collect();
        for seat in [p, p.other()] {
            let view = g.observe(seat);
            let cards = view.library_piles.unwrap().remaining;
            assert_eq!(cards.iter().map(|o| o.id).collect::<Vec<_>>(), ids);
            assert_eq!(view.zone_reveals.len(), expected);
        }
        for &id in &ids {
            let object = g.object_ref(id);
            act(
                &mut g,
                Action::AssignLibraryPile {
                    object,
                    pile: LibraryPile::First,
                },
            );
        }
        assert_eq!(g.actor(), Some(p.other()));
        let mut empty = g.clone();
        branch(
            &mut g,
            Action::ChooseLibraryPile {
                pile: LibraryPile::First,
            },
        );
        act(
            &mut empty,
            Action::ChooseLibraryPile {
                pile: LibraryPile::Second,
            },
        );
        for id in ids {
            assert_eq!(empty.object_view(id).zone, Zone::Graveyard);
            assert_eq!(g.object_view(id).zone, Zone::Hand);
            assert!(g.observe(p.other()).known_hand.contains(&g.object_ref(id)));
        }
    }
}

#[test]
fn assigned_cards_must_still_be_the_same_objects_when_the_pile_is_chosen() {
    const PILES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::PartitionRevealedLibraryPiles(
                AmountValue::Fixed(2),
            )],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::Shock, &PILES)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let a = put(&mut g, p, "Island", Zone::Library);
    let b = put(&mut g, p, "Mountain", Zone::Library);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    pass_pair(&mut g);
    for (id, pile) in [(a, LibraryPile::First), (b, LibraryPile::Second)] {
        let object = g.object_ref(id);
        act(&mut g, Action::AssignLibraryPile { object, pile });
    }
    g.move_object(a, Zone::Exile);
    let departed = g.object_ref(a);
    for viewer in [p, p.other()] {
        let piles = g
            .observe(viewer)
            .library_piles
            .unwrap()
            .revealed_piles
            .unwrap();
        assert!(piles[0].is_empty());
        assert_eq!(piles[1].len(), 1);
    }
    branch(
        &mut g,
        Action::ChooseLibraryPile {
            pile: LibraryPile::First,
        },
    );
    assert_eq!(g.object_ref(a), departed);
    assert_eq!(g.object_view(a).zone, Zone::Exile);
    assert_eq!(g.object_view(b).zone, Zone::Graveyard);
}

#[test]
fn distinct_graveyard_mana_values_are_optional_and_return_the_exact_spell_to_bottom() {
    const RETURN: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ReturnDistinctManaValuesToHand,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(0),
                    optional_skip: None,
                },
                Instruction::PutSourceInLibrary {
                    origin: Zone::Stack,
                    position: LibraryPosition::Bottom,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::Shock, &RETURN)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let ids = ["Forest", "Grizzly Bears", "Bear Cub", "Hill Giant"]
        .map(|n| put(&mut g, p, n, Zone::Graveyard));
    let other = put(&mut g, p.other(), "Island", Zone::Graveyard);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    pass_pair(&mut g);
    let select = |id| Action::SelectGraveyardReturn {
        object: g.object_ref(id),
    };
    let [land, first, duplicate, giant] = ids.map(select);
    let foreign = select(other);
    let mut none = g.clone();
    reject(&mut g, foreign);
    branch(&mut g, first);
    reject(&mut g, duplicate);
    act(&mut g, land);
    act(&mut g, giant);
    for game in [&mut g, &mut none] {
        act(game, Action::FinishEffectChoice);
        settle(game);
        assert_eq!(game.state.players[p.index()].library.first(), Some(&spell));
    }
    for id in ids {
        assert_eq!(none.object_view(id).zone, Zone::Graveyard);
        assert_eq!(
            g.object_view(id).zone,
            if id == ids[2] {
                Zone::Graveyard
            } else {
                Zone::Hand
            }
        );
    }
    for width in [32, 256] {
        let mut wide = scenario(p);
        let mut eligible = Vec::new();
        for _ in 0..width {
            put(&mut wide, p, "Bear Cub", Zone::Graveyard);
            eligible.push(put(&mut wide, p, "Hill Giant", Zone::Graveyard));
        }
        let first = put(&mut wide, p, "Grizzly Bears", Zone::Graveyard);
        let spell = put(&mut wide, p, "Shock", Zone::Hand);
        cast(&mut wide, spell, None);
        pass_pair(&mut wide);
        let object = wide.object_ref(first);
        act(&mut wide, Action::SelectGraveyardReturn { object });
        Game::limit_next_legality_check(128 * wide.state.objects.len());
        let menu = wide.legal_action_space();
        assert!(!menu.manual_actions);
        assert_eq!(
            menu.choices
                .iter()
                .filter_map(|a| match a {
                    Action::SelectGraveyardReturn { object } => Some(object.card),
                    _ => None,
                })
                .collect::<Vec<_>>(),
            eligible
        );
    }
}

#[test]
fn revealed_top_graveyard_offer_belongs_to_the_opponent_and_uses_the_revealed_value() {
    const OFFER: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::RevealTopOpponentMayMillForDamage],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::Shock, &OFFER)]);
    for (name, amount) in [("Hill Giant", 4), ("Forest", 0)] {
        let p = Player::P0;
        let mut g = scenario(p);
        let top = put(&mut g, p, name, Zone::Library);
        let source = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, source, None);
        pass_pair(&mut g);
        assert_eq!(g.actor(), Some(p.other()));
        for viewer in [p, p.other()] {
            let view = g.observe(viewer);
            assert_eq!(
                view.known_library_top[p.index()].unwrap().card,
                g.object_view(top).card
            );
        }
        let mut declined = g.clone();
        branch(&mut g, Action::ChooseOptional { accept: true });
        settle(&mut g);
        assert_eq!(g.object_view(top).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.other().index()].life, 20 - amount);
        act(&mut declined, Action::ChooseOptional { accept: false });
        settle(&mut declined);
        assert_eq!(declined.object_view(top).zone, Zone::Hand);
        assert!(
            declined
                .observe(p.other())
                .known_hand
                .contains(&declined.object_ref(top))
        );
        assert_eq!(declined.state.players[p.other().index()].life, 20);
    }
    let p = Player::P1;
    let mut g = scenario(p);
    for &id in g.state.players[p.index()].library.clone().iter() {
        g.move_object(id, Zone::Exile);
    }
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    pass_pair(&mut g);
    assert_eq!(g.state.pending, Pending::Priority);
    assert_eq!(g.state.players[p.other().index()].life, 20);
    let top = put(&mut g, p, "Hill Giant", Zone::Library);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    pass_pair(&mut g);
    let mut stale = g.clone();
    stale.move_object(top, Zone::Exile);
    stale.move_object(top, Zone::Library);
    assert_ne!(g.object_ref(top), stale.object_ref(top));
    act(&mut stale, Action::ChooseOptional { accept: true });
    assert_eq!(stale.object_view(top).zone, Zone::Library);
    assert_eq!(stale.state.players[p.other().index()].life, 20);
    put(&mut g, p.other(), "Rest in Peace", Zone::Battlefield);
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Exile);
    assert_eq!(g.state.players[p.other().index()].life, 16);
}

#[test]
fn library_entry_has_lasting_haste_and_returns_only_that_actual_entrant() {
    const SUMMON: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::CaptureSearchResult,
                Instruction::search(SearchSpec::to_battlefield(
                    SearchFilter::Kinds(1 | 16),
                    1,
                    false,
                )),
                Instruction::GrantEntryResultKeywords {
                    keywords: Keywords::HASTE,
                    permanent: true,
                },
                Instruction::ScheduleStepWithEntryResult {
                    step: TriggerStep::End,
                    relation: CastRelation::Any,
                    ability: 0,
                },
            ],
        ),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ReturnDelayedBattlefieldObjectsToHand],
        )],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::Shock, &SUMMON)]);
    let p = Player::P1;
    for name in ["Grizzly Bears", "Mind Stone"] {
        let mut g = scenario(p);
        let id = put(&mut g, p, name, Zone::Library);
        let other = put(&mut g, p, "Opt", Zone::Library);
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, spell, None);
        pass_pair(&mut g);
        reject(&mut g, Action::ChooseSearch { card: other });
        let mut none = g.clone();
        act(&mut none, Action::FinishSearch);
        settle(&mut none);
        assert!(none.observe(p).delayed_steps.is_none());
        act(&mut g, Action::ChooseSearch { card: id });
        branch(&mut g, Action::FinishSearch);
        settle(&mut g);
        assert!(g.on_battlefield(id) && g.keywords(id).contains(Keywords::HASTE));
        let mut blink = g.clone();
        blink.move_object(id, Zone::Exile);
        blink.move_object(id, Zone::Battlefield);
        assert!(!blink.keywords(id).contains(Keywords::HASTE));
        g.record_control(g.object_ref(id), p.other(), None);
        for branch in [&mut g, &mut blink] {
            branch.state.active = p.other();
            branch.state.step = Step::Main2;
            branch.give_priority();
            pass_pair(branch);
            assert_eq!(branch.state.stack.len(), 1);
            assert!(branch.state.stack[0].targets.is_empty());
            settle(branch);
        }
        assert_eq!(g.object_view(id).zone, Zone::Hand);
        assert_eq!(g.object_view(id).owner, p);
        assert!(blink.on_battlefield(id));
    }
}
