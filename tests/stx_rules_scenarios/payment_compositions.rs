use crate::support::*;
use rustmage::AdditionalCostRoute;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const ANY: SacrificeFilter = SacrificeFilter {
    kinds: 0,
    keywords: Keywords::NONE,
    source_only: false,
    nonland: false,
    other: false,
    tokens: None,
    subtype: None,
    artifact_enchantment_or_token: false,
};
const CREATURE_FEE: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter { kinds: 1, ..ANY },
        }),
        additional_mana_alternative: Some(ManaCost {
            generic: 3,
            ..ManaCost::ZERO
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const NAMED_COST: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileSourceAndNamed {
                    name: "Divination",
                    amount: 4,
                },
                players: PlayerSet::Controller,
                filter: ANY,
                amount: 4,
                optional_skip: Some(1),
            },
            Instruction::Search(SearchSpec {
                filter: SearchFilter::AllOf(&[
                    SearchFilter::Creature,
                    SearchFilter::Subtype("Dragon"),
                ]),
                maximum: 1,
                destination: SearchDestination::Battlefield,
                tapped: false,
                reveal: false,
            }),
        ],
    ),
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn a_creature_spell_requires_one_sacrifice_or_three_mana_even_if_cast_for_free() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &CREATURE_FEE)]);
    let p = Player::P1;
    for free in [false, true] {
        let mut game = scenario(p);
        let spell = spawn(
            &mut game,
            p,
            Card::GrizzlyBears,
            if free { Zone::Exile } else { Zone::Hand },
        );
        let start = if free {
            game.grant_exile_free_permission_until_end(p, game.object_ref(spell));
            Action::AnnounceExileFree {
                card: spell,
                face: CastFace::Normal,
                flash_surcharge: false,
            }
        } else {
            Action::AnnounceCast { card: spell }
        };
        let base = if free { [0; 6] } else { [0, 0, 0, 0, 1, 1] };
        game.state.players[p.index()].mana = base;
        reject(&mut game, start.clone());
        let fodder = put(&mut game, p, "Goblin Piker", Zone::Battlefield);
        let rival = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
        let artifact = put(&mut game, p, "Short Bow", Zone::Battlefield);
        game.state.players[p.index()].mana[5] += 3;
        act(&mut game, start);
        let routes = game.observe(p).cost_choices;
        assert_eq!(routes.len(), 2);
        assert!(game.observe(p.other()).cost_choices.is_empty());
        let root = game.snapshot();
        for route in [AdditionalCostRoute::Mana, AdditionalCostRoute::Nonmana] {
            game.restore(&root).unwrap();
            let cost = routes
                .iter()
                .find(|row| row.additional_cost_route == Some(route))
                .unwrap()
                .index;
            act(&mut game, Action::ChooseSpellCost { cost });
            let mut payment = base;
            if route == AdditionalCostRoute::Mana {
                payment[5] += 3;
            }
            for _ in 0..8 {
                match game.state.pending {
                    Pending::Priority => break,
                    Pending::CastCosts { .. } => {
                        choose(&mut game, |a| matches!(a, Action::ChooseCastCost { .. }))
                    }
                    Pending::AdditionalCost { .. } => {
                        for id in [rival, artifact] {
                            let object = game.object_ref(id);
                            reject(&mut game, Action::ChooseAdditionalCost { object });
                        }
                        let object = game.object_ref(fodder);
                        act(&mut game, Action::ChooseAdditionalCost { object });
                    }
                    Pending::PayCosts { .. } => {
                        if route == AdditionalCostRoute::Mana {
                            reject(&mut game, Action::PayCosts { payment: base });
                        }
                        act(&mut game, Action::PayCosts { payment });
                    }
                    ref pending => panic!("unexpected creature cost choice {pending:?}"),
                }
            }
            let receipt = game.state.stack.last().unwrap().cast.unwrap();
            assert_eq!(receipt.additional_cost_route, Some(route));
            assert_eq!(receipt.payment, payment);
            assert_eq!(
                game.object_view(fodder).zone == Zone::Graveyard,
                route == AdditionalCostRoute::Nonmana
            );
            settle(&mut game);
            assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
        }
    }
}

#[test]
fn four_named_graveyard_cards_and_the_exact_resolving_spell_or_copy_pay_as_one_cost() {
    let copier = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Divination, &NAMED_COST), (copier, &COPY)]);
    let p = Player::P0;
    for copied in [false, true] {
        let mut game = scenario(p);
        let named = [(); 4].map(|_| put(&mut game, p, "Divination", Zone::Graveyard));
        let rival = put(&mut game, p.other(), "Divination", Zone::Graveyard);
        let dragon = put(&mut game, p, "Shivan Dragon", Zone::Library);
        let other = put(&mut game, p, "Hill Giant", Zone::Library);
        let spell = put(&mut game, p, "Divination", Zone::Hand);
        cast(&mut game, spell, None);
        if copied {
            let copy = spawn(&mut game, p, copier, Zone::Hand);
            cast(&mut game, copy, Some(Target::Spell(spell)));
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
        }
        let item = game.state.stack.last().unwrap();
        assert_eq!(item.is_copy, copied);
        let source = item.source.unwrap().object;
        assert_eq!(source.card != spell, copied);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let outside = game.object_ref(rival);
        reject(&mut game, Action::SelectResolutionExile { object: outside });
        let refs = named.map(|id| game.object_ref(id));
        for &object in &refs[..3] {
            act(&mut game, Action::SelectResolutionExile { object });
            reject(&mut game, Action::SelectResolutionExile { object });
            assert_eq!(game.object_view(object.card).zone, Zone::Graveyard);
        }
        let root = game.snapshot();
        let mut declined = game.clone();
        act(&mut declined, Action::DeclineEffectPayment);
        assert!(declined.observe(p).search_choice.is_none());
        assert!(refs.iter().all(|r| declined.object_ref(r.card) == *r));
        let mut stale = game.clone();
        stale.move_object(named[0], Zone::Exile);
        stale.move_object(named[0], Zone::Graveyard);
        act(
            &mut stale,
            Action::SelectResolutionExile { object: refs[3] },
        );
        assert!(stale.observe(p).search_choice.is_none());
        assert!(refs[1..].iter().all(|r| stale.object_ref(r.card) == *r));
        let action = Action::SelectResolutionExile { object: refs[3] };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&root).unwrap();
        for id in named {
            assert_eq!(game.object_view(id).zone, Zone::Exile);
        }
        assert_eq!(game.object_view(source.card).zone, Zone::Exile);
        if copied {
            assert_eq!(game.object_view(spell).zone, Zone::Stack);
        }
        reject(&mut game, Action::ChooseSearch { card: other });
        act(&mut game, Action::ChooseSearch { card: dragon });
        act(&mut game, Action::FinishSearch);
        settle(&mut game);
        assert_eq!(game.object_view(dragon).zone, Zone::Battlefield);
        if copied {
            assert_eq!(game.object_view(source.card).zone, Zone::Outside);
        }
        assert_eq!(
            game.object_view(spell).zone,
            if copied { Zone::Graveyard } else { Zone::Exile }
        );
    }
}
