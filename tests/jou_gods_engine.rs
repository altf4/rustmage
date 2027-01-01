//! Draw evidence, ownership on departure and searches during resolution.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const FIRST_DRAW: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::RevealFirstOwnTurnDraw {
            land: 0,
            nonland: 1,
        }],
    }],
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::RevealedFirstDraw, &[Instruction::draw(1)]),
        TriggeredAbility {
            condition: TriggerCondition::RevealedFirstDraw,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(3)],
        },
    ],
    ..CardRules::EMPTY
};

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[track_caller]
fn branch(g: &mut Game, action: Action) {
    let actor = g.actor().unwrap();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let saved = g.snapshot();
    let mut indexed = g.clone();
    indexed.apply_index(actor, g.revision(), index).unwrap();
    act(g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.snapshot(), saved);
}

#[test]
fn first_actual_draw_is_public_after_replacement_and_resumes_before_the_land_trigger() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &FIRST_DRAW)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let draw = put(&mut g, p, "Quick Study", Zone::Hand);
        let extra = put(&mut g, p, "Bear Cub", Zone::Library);
        let first = put(&mut g, p, "Island", Zone::Library);
        let replaced = put(&mut g, p, "Swamp", Zone::Library);
        g.replace_next_draw_with_top_exile_play(p, g.object_ref(source));
        cast(&mut g, draw, None);
        pass_pair(&mut g);
        assert_eq!(g.object_view(replaced).zone, Zone::Exile);
        assert_eq!(g.object_view(first).zone, Zone::Hand);
        assert_eq!(g.object_view(extra).zone, Zone::Library);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
        assert_eq!(g.state.stack.len(), 1);
        assert!(
            g.observe(p.other())
                .known_hand
                .contains(&g.object_ref(first))
        );
        assert!(g.observe(p).first_draw_reveal.is_none());
        g.move_object(source, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(g.object_view(extra).zone, Zone::Hand);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
        assert!(
            !g.observe(p.other())
                .known_hand
                .contains(&g.object_ref(extra))
        );
    }
}

#[test]
fn nonland_reveal_is_independent_of_optional_reveals_and_waits_for_the_complete_draw() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &FIRST_DRAW)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    put(&mut g, p, "God-Eternal Kefnet", Zone::Battlefield);
    let draw = put(&mut g, p, "Quick Study", Zone::Hand);
    let second = put(&mut g, p, "Mountain", Zone::Library);
    let first = put(&mut g, p, "Bear Cub", Zone::Library);
    cast(&mut g, draw, None);
    pass_pair(&mut g);
    assert!(
        g.observe(p.other())
            .known_hand
            .contains(&g.object_ref(first))
    );
    assert!(g.observe(p.other()).first_draw_reveal.is_none());
    assert!(g.observe(p).first_draw_reveal.is_some());
    assert_eq!(g.object_view(second).zone, Zone::Library);
    branch(&mut g, Action::DeclineDrawnCardReveal);
    assert_eq!(g.object_view(second).zone, Zone::Hand);
    assert!(
        !g.observe(p.other())
            .known_hand
            .contains(&g.object_ref(second))
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    branch(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    g.move_object(source, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 17);
}

#[test]
fn first_draw_on_an_opponents_turn_and_later_draws_after_entry_stay_private() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &FIRST_DRAW)]);
    let p = Player::P1;
    for own_turn in [true, false] {
        let mut g = scenario(if own_turn { p } else { p.other() });
        if own_turn {
            assert!(g.draw_one_unreplaced(p));
        }
        put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let draw = put(&mut g, p, "Quick Study", Zone::Hand);
        let first = put(&mut g, p, "Swamp", Zone::Library);
        if !own_turn {
            act(&mut g, Action::Pass);
        }
        cast(&mut g, draw, None);
        pass_pair(&mut g);
        assert_eq!(g.object_view(first).zone, Zone::Hand);
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            if own_turn { 3 } else { 2 }
        );
        assert!(
            !g.observe(p.other())
                .known_hand
                .contains(&g.object_ref(first))
        );
        assert!(g.state.stack.is_empty());
    }
}

const OWNED_DEATH: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: CREATURE_KIND,
            subject: DepartureSubject::OtherOwnedBySourceController,
            destinations: &[Zone::Graveyard],
            ..DepartureRule::ANY
        }),
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::MayPayCosts {
                payer: PlayerSet::Targeted,
                costs: &[ResolutionCost::life(AmountValue::Fixed(3))],
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::ReturnEventCardToHand,
        ],
    }],
    ..CardRules::EMPTY
};

fn target_opponent(g: &mut Game, p: Player) {
    reject(
        g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    branch(
        g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    assert_eq!(g.state.stack.len(), 1);
}

#[test]
fn owned_deaths_exclude_self_and_follow_the_exact_graveyard_arrival_unless_paid() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &OWNED_DEATH)]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut g = scenario(p);
        let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let owned = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let borrowed = put(&mut g, q, "Grizzly Bears", Zone::Battlefield);
        let swap = put(&mut g, p, "Switcheroo", Zone::Hand);
        let sweep = put(&mut g, p, "Day of Judgment", Zone::Hand);
        announce(&mut g, swap, &[Target::Card(owned), Target::Card(borrowed)]);
        settle(&mut g);
        assert_eq!(g.object_view(owned).controller, q);
        assert_eq!(g.object_view(borrowed).controller, p);
        cast(&mut g, sweep, None);
        pass_pair(&mut g);
        target_opponent(&mut g, p);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);

        let mut moved = g.clone();
        moved.move_object(owned, Zone::Exile);
        moved.move_object(owned, Zone::Graveyard);
        pass_pair(&mut moved);
        branch(&mut moved, Action::DeclineResolutionLife);
        assert_eq!(moved.object_view(owned).zone, Zone::Graveyard);

        let mut protected = g.clone();
        put(&mut protected, q, "Leyline of Sanctity", Zone::Battlefield);
        settle(&mut protected);
        assert_eq!(protected.object_view(owned).zone, Zone::Graveyard);
        assert_eq!(protected.state.players[q.index()].life, 20);

        pass_pair(&mut g);
        assert_eq!(g.actor(), Some(q));
        let mut paid = g.clone();
        branch(&mut paid, Action::PayResolutionLife);
        assert_eq!(paid.state.players[q.index()].life, 17);
        assert_eq!(paid.object_view(owned).zone, Zone::Graveyard);
        branch(&mut g, Action::DeclineResolutionLife);
        assert_eq!(g.object_view(owned).zone, Zone::Hand);
        assert_eq!(g.object_view(borrowed).zone, Zone::Graveyard);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        assert_eq!(g.state.players[q.index()].life, 20);
    }
}

#[test]
fn death_of_an_owned_token_still_offers_life_but_a_replaced_death_does_not() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &OWNED_DEATH)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.create_tokens(p, Card::from_catalogue_id(5318), 1, false);
    let sweep = put(&mut g, p, "Day of Judgment", Zone::Hand);
    let mut exiled = g.clone();
    put(&mut exiled, p, "Rest in Peace", Zone::Battlefield);
    cast(&mut exiled, sweep, None);
    settle(&mut exiled);
    assert_eq!(exiled.state.players[q.index()].life, 20);
    cast(&mut g, sweep, None);
    pass_pair(&mut g);
    target_opponent(&mut g, p);
    for life in [2, 3, 20] {
        let mut trial = g.clone();
        trial.state.players[q.index()].life = life;
        pass_pair(&mut trial);
        assert_eq!(trial.actor(), Some(q));
        if life < 3 {
            reject(&mut trial, Action::PayResolutionLife);
            branch(&mut trial, Action::DeclineResolutionLife);
        } else {
            branch(&mut trial, Action::PayResolutionLife);
            assert_eq!(trial.state.players[q.index()].life, life - 3);
            assert_eq!(trial.outcome().is_some(), life == 3);
        }
        assert_eq!(trial.hand_count(p), 0);
    }
}

const DISCARD_SEARCH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesUntapped,
        &[
            Instruction::may_pay(
                &[ResolutionCost {
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost {
                            filter: SacrificeFilter {
                                nonland: true,
                                ..SacrificeFilter::ANY
                            },
                            ..AdditionalCost::DISCARD
                        },
                        count: 1,
                    }),
                    ..ResolutionCost::FREE
                }],
                1,
            ),
            Instruction::SearchExactManaValueToHand(AmountValue::PaidDiscardManaValue),
        ],
    )],
    ..CardRules::EMPTY
};

#[test]
fn optional_discard_search_uses_paid_mana_value_in_the_same_resolution() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DISCARD_SEARCH)]);
    let p = Player::P0;
    for (discard, candidate, destination) in [
        ("Fire // Ice", "Day of Judgment", Zone::Graveyard),
        ("Stonecoil Serpent", "Island", Zone::Graveyard),
        ("Fiery Temper", "Divination", Zone::Exile),
    ] {
        let mut g = scenario(p);
        let source = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
        let untap = put(&mut g, p, "Vitalize", Zone::Hand);
        let paid = put(&mut g, p, discard, Zone::Hand);
        let land = put(&mut g, p, "Swamp", Zone::Hand);
        let found = put(&mut g, p, candidate, Zone::Library);
        let wrong = put(&mut g, p, "Bear Cub", Zone::Library);
        g.state.objects[source as usize].tapped = true;
        cast(&mut g, untap, None);
        pass_pair(&mut g);
        assert!(!g.object_view(source).tapped);
        assert_eq!(g.state.stack.len(), 1);
        g.move_object(source, Zone::Graveyard);
        pass_pair(&mut g);
        let object = g.object_ref(land);
        reject(&mut g, Action::ChooseAdditionalCost { object });
        let mut declined = g.clone();
        branch(&mut declined, Action::DeclineResolutionMana);
        assert_eq!(declined.object_view(paid).zone, Zone::Hand);
        assert!(declined.state.resolving.is_none());
        let object = g.object_ref(paid);
        branch(&mut g, Action::ChooseAdditionalCost { object });
        assert!(
            g.observe(p.other())
                .resolution_payment
                .unwrap()
                .selected_objects
                .is_empty()
        );
        branch(&mut g, Action::PayResolutionMana { payment: [0; 6] });
        assert_eq!(g.object_view(paid).zone, destination);
        assert!(g.state.stack.is_empty());
        assert!(g.observe(p).search_choice.is_some());
        assert!(g.observe(p.other()).search_choice.is_none());
        reject(&mut g, Action::ChooseSearch { card: wrong });
        let mut missed = g.clone();
        let seed = missed.state.rng.0;
        branch(&mut missed, Action::FinishSearch);
        assert_ne!(missed.state.rng.0, seed);
        assert_eq!(missed.object_view(found).zone, Zone::Library);
        branch(&mut g, Action::ChooseSearch { card: found });
        branch(&mut g, Action::FinishSearch);
        assert_eq!(g.object_view(found).zone, Zone::Hand);
        assert!(
            g.observe(p.other())
                .known_hand
                .contains(&g.object_ref(found))
        );
        assert_eq!(g.object_view(land).zone, Zone::Hand);
    }
}
