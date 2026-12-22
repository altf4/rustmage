//! Private spell offers made while another spell or ability is resolving.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const LEGENDARY_OFFER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CastOwnedHandGraveyardExileFree(
            CastFilter::Legendary,
        )],
    ),
    ..CardRules::EMPTY
};
const HIDE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileControllerLibraryTopLinkedFaceDown(1)],
    ),
    ..CardRules::EMPTY
};
const FORETOLD: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            generic: 5,
            colored: [0; 6],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn spell_offer(game: &mut Game, source: CardId) {
    cast(game, source, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert!(matches!(
        game.state.pending,
        Pending::ResolutionCasts { .. }
    ));
}

fn proposed(game: &Game, id: CardId, face: CastFace) -> Action {
    let object = game.object_ref(id);
    match game.object_view(id).zone {
        Zone::Hand => Action::CastFreeDuringResolution { object, face },
        _ => Action::CastExiledDuringResolution { object, face },
    }
}

fn pay_child(game: &mut Game) {
    if game.state.announcing.is_some() {
        pay(game);
    }
}

#[test]
fn owned_legendary_offer_respects_exile_look_permission_ownership_and_proposed_spell_face() {
    let mite = Card::from_name("Skrelv, Defector Mite").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Divination, &LEGENDARY_OFFER),
        (Card::from_name("Opt").unwrap(), &HIDE),
        (mite, &FORETOLD),
    ]);
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let hidden = spawn(&mut game, p, mite, Zone::Library);
    let hide = put(&mut game, p, "Opt", Zone::Hand);
    cast(&mut game, hide, None);
    settle(&mut game);
    assert_eq!(game.object_view(hidden).zone, Zone::Exile);
    for viewer in [p, q] {
        assert!(game.observe(viewer).objects.iter().all(|o| o.id != hidden));
    }

    let foretell = spawn(&mut game, p, mite, Zone::Hand);
    let old_hand = game.object_ref(foretell);
    act(&mut game, Action::AnnounceForetell { object: old_hand });
    choose(&mut game, |a| matches!(a, Action::PayForetell { .. }));
    let foretold = game.object_ref(foretell);
    assert_ne!(old_hand, foretold);
    reject(
        &mut game,
        Action::AnnounceForetold {
            object: foretold,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    let hand = put(
        &mut game,
        p,
        "Blex, Vexing Pest // Search for Blex",
        Zone::Hand,
    );
    let grave = put(
        &mut game,
        p,
        "Shaile, Dean of Radiance // Embrose, Dean of Shadow",
        Zone::Graveyard,
    );
    let public_exile = put(&mut game, p, "The Goose Mother", Zone::Exile);
    let nonlegend = put(&mut game, p, "Bear Cub", Zone::Exile);
    let foreign: Vec<_> = [Zone::Hand, Zone::Graveyard, Zone::Exile]
        .map(|zone| spawn(&mut game, q, mite, zone))
        .into();
    let source = put(&mut game, p, "Divination", Zone::Hand);
    spell_offer(&mut game, source);
    game.state.players[p.index()].mana = [0; 6];
    let own = game.observe(p).resolution_free_casts.unwrap();
    assert!(own.include_owned_viewable_exile);
    assert!(!own.remaining.contains(&game.object_ref(hidden)));
    assert!(own.remaining.contains(&foretold));
    assert!(game.observe(q).resolution_free_casts.is_none());
    assert!(
        game.observe(q)
            .objects
            .iter()
            .all(|o| o.id != foretell && o.id != hand)
    );
    for id in foreign.into_iter().chain([hidden, nonlegend]) {
        let action = proposed(&game, id, CastFace::Normal);
        reject(&mut game, action);
    }
    let wrong_face = proposed(&game, hand, CastFace::Back);
    reject(&mut game, wrong_face);
    reject(
        &mut game,
        Action::CastExiledDuringResolution {
            object: old_hand,
            face: CastFace::Normal,
        },
    );
    let checkpoint = game.snapshot();
    for (id, face, origin) in [
        (hand, CastFace::Normal, Zone::Hand),
        (grave, CastFace::Back, Zone::Graveyard),
        (public_exile, CastFace::Normal, Zone::Exile),
        (foretell, CastFace::Normal, Zone::Exile),
    ] {
        let action = proposed(&game, id, face);
        let revision = game.revision();
        let at = game
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(p, revision, at).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        if id == public_exile {
            reject(&mut game, Action::ChooseX { value: 1 });
        }
        pay_child(&mut game);
        let child = game.state.stack.last().unwrap();
        let receipt = child.cast.unwrap();
        assert_eq!(
            (
                receipt.method,
                receipt.face,
                receipt.origin,
                receipt.payment
            ),
            (CastMethod::Free, face, origin, [0; 6])
        );
        assert_eq!(receipt.was_foretold, id == foretell);
        if id == public_exile {
            assert_eq!(child.x, Some(0));
        }
        assert!(game.observe(q).stack.iter().any(|s| s.id == child.id));
        assert!(
            game.legal_actions()
                .iter()
                .all(|a| matches!(a, Action::FinishResolutionCasts | Action::Concede))
        );
        act(&mut game, Action::FinishResolutionCasts);
        settle(&mut game);
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
        assert_eq!(game.object_view(hidden).zone, Zone::Exile);
        game.restore(&checkpoint).unwrap();
    }
    act(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    assert_eq!(game.object_view(foretell).zone, Zone::Exile);
    assert!(game.observe(q).objects.iter().all(|o| o.id != foretell));
}

const TOP_FOUR: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CastLibraryTopFree(4),
            Instruction::BottomLookedLibraryRandom,
        ],
    ),
    ..CardRules::EMPTY
};

fn finish_and_check_bottom(game: &mut Game, p: Player, remaining: &[CardId], untouched: &[CardId]) {
    // The offer is still open while its child is announced and committed.
    let mut bottom = remaining.to_vec();
    let mut rng = game.state.rng;
    rng.shuffle(&mut bottom);
    act(game, Action::FinishResolutionCasts);
    bottom.extend_from_slice(untouched);
    assert_eq!(
        &game.state.players[p.index()].library[..],
        bottom.as_slice()
    );
    assert_eq!(game.state.rng, rng);
    for viewer in [p, p.other()] {
        assert!(game.observe(viewer).library_cast_look.is_none());
    }
}

#[test]
fn four_private_library_cards_allow_one_free_spell_then_shuffle_only_the_actual_remainder() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &TOP_FOUR)]);
    let p = Player::P0;
    for allow_discard in [false, true] {
        let mut game = scenario(p);
        let spare = allow_discard.then(|| put(&mut game, p, "Bear Cub", Zone::Hand));
        let fifth = put(&mut game, p, "Llanowar Elves", Zone::Library);
        let untouched = game.state.players[p.index()].library.clone();
        let dragon = put(&mut game, p, "Shivan Dragon", Zone::Library);
        let score = put(&mut game, p, "Big Score", Zone::Library);
        let mdfc = put(
            &mut game,
            p,
            "Shaile, Dean of Radiance // Embrose, Dean of Shadow",
            Zone::Library,
        );
        let land = put(&mut game, p, "Forest", Zone::Library);
        let source = put(&mut game, p, "Divination", Zone::Hand);
        spell_offer(&mut game, source);
        game.state.players[p.index()].mana = [0; 6];
        let top = [land, mdfc, score, dragon];
        let own = game.observe(p).library_cast_look.unwrap();
        assert!(!own.public);
        assert_eq!(own.cards.iter().map(|o| o.id).collect::<Vec<_>>(), top);
        let other = game.observe(p.other());
        assert!(other.library_cast_look.is_none() && other.resolution_free_casts.is_none());
        assert!(other.objects.iter().all(|o| !top.contains(&o.id)));
        for id in [fifth, land] {
            let invalid = proposed(&game, id, CastFace::Normal);
            reject(&mut game, invalid);
        }
        reject(&mut game, Action::PlayLand { card: land });
        assert!(
            game.legal_actions()
                .contains(&proposed(&game, dragon, CastFace::Normal))
        );
        let try_score = proposed(&game, score, CastFace::Normal);
        assert_eq!(game.legal_actions().contains(&try_score), allow_discard);
        let before = game.snapshot();
        let mut decline = game.clone();
        finish_and_check_bottom(&mut decline, p, &top, &untouched);
        let mut chosen = game.clone();
        let action = proposed(&game, mdfc, CastFace::Back);
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        let mut indexed = game.clone();
        act(&mut chosen, action);
        indexed.apply_index(p, revision, index).unwrap();
        assert_eq!(chosen.snapshot(), indexed.snapshot());
        pay_child(&mut chosen);
        let cast = chosen.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(
            (cast.method, cast.origin, cast.face, cast.payment),
            (CastMethod::Free, Zone::Library, CastFace::Back, [0; 6])
        );
        let wrong = proposed(&chosen, dragon, CastFace::Normal);
        reject(&mut chosen, wrong);
        finish_and_check_bottom(&mut chosen, p, &[land, score, dragon], &untouched);
        settle(&mut chosen);
        assert_eq!(chosen.object_view(mdfc).zone, Zone::Battlefield);
        indexed.restore(&before).unwrap();
        finish_and_check_bottom(&mut indexed, p, &top, &untouched);
        assert_eq!(indexed.snapshot(), decline.snapshot());
        if let Some(discard) = spare {
            let cost = game.object_ref(discard);
            act(&mut game, try_score);
            act(&mut game, Action::ChooseAdditionalCost { object: cost });
            pay_child(&mut game);
            assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
            finish_and_check_bottom(&mut game, p, &[land, mdfc, dragon], &untouched);
            settle(&mut game);
            assert_eq!(game.object_view(score).zone, Zone::Graveyard);
            assert_eq!(game.object_view(fifth).zone, Zone::Hand);
            assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
        } else {
            reject(&mut game, try_score);
        }
    }
}

#[test]
fn a_short_all_land_library_is_private_and_every_card_can_remain_uncast() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &TOP_FOUR)]);
    let p = Player::P1;
    let mut game = scenario(p);
    while game.state.players[p.index()].library.len() > 2 {
        let id = game.top_library_card(p).unwrap();
        game.move_object(id, Zone::Hand);
    }
    let top: Vec<_> = game.state.players[p.index()]
        .library
        .iter()
        .rev()
        .copied()
        .collect();
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    spell_offer(&mut game, spell);
    assert_eq!(game.observe(p).library_cast_look.unwrap().cards.len(), 2);
    assert!(game.observe(p.other()).library_cast_look.is_none());
    assert!(
        game.legal_actions()
            .iter()
            .all(|a| matches!(a, Action::FinishResolutionCasts | Action::Concede))
    );
    finish_and_check_bottom(&mut game, p, &top, &[]);
}

const GREATEST_OTHER: AmountValue = AmountValue::Sum(&[
    AmountValue::Stat(StatValue::GreatestManaValue(CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 0,
        exclude: 0,
        subtype: None,
        basic: false,
        other: true,
        cards_only: false,
    })),
    AmountValue::Fixed(1),
]);

const GREATNESS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CastHandPermanentFreeAtManaValue(GREATEST_OTHER),
            Instruction::IfOfferedCastCommitted { skip: 1 },
            Instruction::Scry(1),
        ],
    }],
    ..CardRules::EMPTY
};

fn reach(game: &mut Game, expected: impl Fn(&Game) -> bool) {
    for _ in 0..80 {
        if expected(game) {
            return;
        }
        choose(game, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
            )
        });
    }
    panic!("did not reach the required game state");
}

#[test]
fn greatest_other_permanent_is_sampled_during_upkeep_resolution_and_only_a_committed_cast_skips_scry()
 {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Phyrexian Arena").unwrap(), &GREATNESS)]);
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(q);
    let source = put(&mut game, p, "Phyrexian Arena", Zone::Battlefield);
    put(&mut game, q, "Portal to Phyrexia", Zone::Battlefield);
    let top = put(&mut game, p, "Opt", Zone::Library);
    let plains = [(); 3].map(|_| put(&mut game, p, "Plains", Zone::Battlefield));
    let islands = [(); 3].map(|_| put(&mut game, q, "Island", Zone::Battlefield));
    let counter = put(&mut game, q, "Cancel", Zone::Hand);
    let one = put(&mut game, p, "Savannah Lions", Zone::Hand);
    let aura = put(&mut game, p, "Witness Protection", Zone::Hand);
    let flash = put(&mut game, p, "Aven Interrupter", Zone::Hand);
    let four = put(&mut game, p, "Hill Giant", Zone::Hand);
    let face = put(
        &mut game,
        p,
        "Shaile, Dean of Radiance // Embrose, Dean of Shadow",
        Zone::Hand,
    );
    reach(&mut game, |g| {
        g.state.step == Step::Upkeep
            && g.state.active == p
            && g.state.pending == Pending::Priority
            && g.state
                .stack
                .last()
                .is_some_and(|s| s.source.is_some_and(|s| s.id == source))
    });
    let mut at_one = game.clone();
    reach(&mut at_one, |g| {
        matches!(g.state.pending, Pending::ResolutionCasts { .. })
    });
    let own = at_one.observe(p).resolution_free_casts.unwrap();
    assert_eq!(own.remaining_mana_value, Some(1));
    assert!(at_one.observe(q).resolution_free_casts.is_none());
    assert!(
        at_one
            .legal_actions()
            .contains(&proposed(&at_one, one, CastFace::Normal))
    );
    for id in [aura, flash, four] {
        let invalid = proposed(&at_one, id, CastFace::Normal);
        reject(&mut at_one, invalid);
    }
    act(&mut at_one, Action::FinishResolutionCasts);
    let scry = at_one.observe(p).library_choice.unwrap();
    assert_eq!(
        scry.remaining.iter().map(|o| o.id).collect::<Vec<_>>(),
        [top]
    );
    assert!(at_one.observe(q).library_choice.is_none());
    act(
        &mut at_one,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_eq!(at_one.state.players[p.index()].library.first(), Some(&top));

    for card in plains {
        act(&mut game, Action::TapMana { card });
    }
    cast(&mut game, flash, None);
    reach(&mut game, |g| {
        matches!(g.state.pending, Pending::ResolutionCasts { .. })
    });
    assert!(game.on_battlefield(flash));
    assert_eq!(
        game.observe(p)
            .resolution_free_casts
            .unwrap()
            .remaining_mana_value,
        Some(4)
    );
    for (id, proposed_face) in [(one, CastFace::Normal), (face, CastFace::Normal)] {
        let invalid = proposed(&game, id, proposed_face);
        reject(&mut game, invalid);
    }
    assert!(
        game.legal_actions()
            .contains(&proposed(&game, face, CastFace::Back))
    );
    let action = proposed(&game, four, CastFace::Normal);
    let checkpoint = game.snapshot();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(p, revision, index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    pay_child(&mut game);
    act(&mut game, Action::FinishResolutionCasts);
    assert!(game.observe(p).library_choice.is_none());
    assert_eq!(game.top_library_card(p), Some(top));
    if game.actor() != Some(q) {
        act(&mut game, Action::Pass);
    }
    for card in islands {
        act(&mut game, Action::TapMana { card });
    }
    cast(&mut game, counter, Some(Target::Spell(four)));
    settle(&mut game);
    assert_eq!(game.object_view(four).zone, Zone::Graveyard);
    assert_eq!(game.top_library_card(p), Some(top));
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, Action::FinishResolutionCasts);
    assert_eq!(
        indexed.observe(p).library_choice.unwrap().remaining[0].id,
        top
    );
}

#[test]
fn exact_hand_permanent_requires_its_additional_cost_even_when_mana_is_waived() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Phyrexian Arena").unwrap(), &GREATNESS)]);
    let p = Player::P0;
    for has_cost in [false, true] {
        let mut g = scenario(p.other());
        put(&mut g, p, "Phyrexian Arena", Zone::Battlefield);
        let lancer = put(&mut g, p, "Cobbled Lancer", Zone::Hand);
        let body = has_cost.then(|| put(&mut g, p, "Bear Cub", Zone::Graveyard));
        reach(&mut g, |g| {
            matches!(g.state.pending, Pending::ResolutionCasts { .. })
        });
        let cast = proposed(&g, lancer, CastFace::Normal);
        if let Some(body) = body {
            let object = g.object_ref(body);
            act(&mut g, cast);
            act(&mut g, Action::ChooseAdditionalCost { object });
            pay_child(&mut g);
            assert_eq!(g.object_view(body).zone, Zone::Exile);
            act(&mut g, Action::FinishResolutionCasts);
            settle(&mut g);
            assert!(g.on_battlefield(lancer));
            assert!(g.observe(p).library_choice.is_none());
        } else {
            reject(&mut g, cast);
            act(&mut g, Action::FinishResolutionCasts);
            assert_eq!(g.observe(p).library_choice.unwrap().remaining.len(), 1);
        }
    }
}

const REVEAL_OR_PAY_ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        reveal_hand_subtype_or_pay: Some(RevealHandSubtypeCost {
            subtype: "Giant",
            fallback_generic: 2,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::CastFilteredHandFree(
            CastFilter::InstantSorcery,
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn reveal_or_pay_uses_only_other_cards_in_hand_and_reveals_only_the_selected_subtype_match() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &REVEAL_OR_PAY_ATTACKER)]);
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Hill Giant", Zone::Hand);
    let field = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let foreign = put(&mut game, q, "Hill Giant", Zone::Hand);
    let bystander = put(&mut game, p, "Bear Cub", Zone::Hand);
    let base = [0, 0, 0, 1, 0, 3];
    let extra = [0, 0, 0, 1, 0, 5];
    game.state.players[p.index()].mana = base;
    reject(&mut game, Action::AnnounceCast { card: spell });
    let mut paid = game.clone();
    paid.state.players[p.index()].mana = extra;
    act(&mut paid, Action::AnnounceCast { card: spell });
    reject(&mut paid, Action::ChooseCastBehold { pay: true });
    act(&mut paid, Action::ChooseCastBehold { pay: false });
    act(&mut paid, Action::PayCosts { payment: extra });
    assert_eq!(
        paid.state.stack.last().unwrap().cast.unwrap().payment,
        extra
    );
    assert!(paid.observe(q).known_hand.is_empty());
    settle(&mut paid);
    assert!(paid.on_battlefield(spell));

    let native = put(&mut game, p, "Hill Giant", Zone::Hand);
    let kindred = put(&mut game, p, "Nameless Inversion", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, Action::ChooseCastBehold { pay: false });
    act(&mut game, Action::ChooseCastBehold { pay: true });
    pay(&mut game);
    let row = game
        .state
        .announcing
        .as_ref()
        .unwrap()
        .cast_costs
        .as_ref()
        .unwrap()
        .clauses
        .iter()
        .position(|r| r.clause == CastCostClause::RevealHandSubtype("Giant"))
        .unwrap();
    act(&mut game, Action::ChooseCastCost { clause: row as u16 });
    Game::limit_next_legality_check(0);
    let partial = game.observe(p);
    assert!(partial.manual_actions && partial.actions.is_empty());
    assert!(partial.behold_cost.unwrap().candidates.is_empty());
    let choices = game.observe(p).behold_cost.unwrap();
    assert_eq!(
        choices.candidates,
        [game.object_ref(native), game.object_ref(kindred)]
    );
    assert!(game.observe(q).behold_cost.is_none());
    assert!(game.observe(q).known_hand.is_empty());
    for wrong in [spell, field, foreign, bystander] {
        let object = game.object_ref(wrong);
        reject(&mut game, Action::ChooseBeholdCost { object });
    }
    let original = game.snapshot();
    for id in [kindred, native] {
        let object = game.object_ref(id);
        let choice = Action::ChooseBeholdCost { object };
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &choice)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(p, revision, index).unwrap();
        act(&mut game, choice);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.state.stack.last().unwrap().cast.unwrap().payment, base);
        assert_eq!(game.observe(q).known_hand, [object]);
        assert_eq!(game.object_view(id).zone, Zone::Hand);
        settle(&mut game);
        assert!(game.on_battlefield(spell));
        game.restore(&original).unwrap();
    }
}

#[test]
fn an_attack_can_cast_a_hand_sorcery_face_or_an_instant_with_its_mandatory_discard() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &REVEAL_OR_PAY_ATTACKER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let attacker = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let cub = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let modal = put(
        &mut game,
        p,
        "Augmenter Pugilist // Echoing Equation",
        Zone::Hand,
    );
    let instant = put(&mut game, p, "Big Score", Zone::Hand);
    let spare = put(&mut game, p, "Forest", Zone::Hand);
    let grave = put(&mut game, p, "Divination", Zone::Graveyard);
    let foreign = put(&mut game, p.other(), "Opt", Zone::Hand);
    reach(&mut game, |g| g.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    reach(&mut game, |g| {
        matches!(g.state.pending, Pending::ResolutionCasts { .. })
    });
    assert!(game.observe(p.other()).resolution_free_casts.is_none());
    for id in [modal, spare, grave, foreign] {
        let wrong = proposed(&game, id, CastFace::Normal);
        reject(&mut game, wrong);
    }
    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    assert_eq!(decline.object_view(modal).zone, Zone::Hand);
    assert_eq!(decline.object_view(instant).zone, Zone::Hand);
    assert_eq!(stats(&decline, cub), (2, 2));
    let mut copy = game.clone();
    let sorcery = proposed(&copy, modal, CastFace::Back);
    act(&mut copy, sorcery);
    act(
        &mut copy,
        Action::ChooseTarget {
            target: Target::Card(attacker),
        },
    );
    pay_child(&mut copy);
    let cast = copy.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (cast.face, cast.origin, cast.method, cast.payment),
        (CastFace::Back, Zone::Hand, CastMethod::Free, [0; 6])
    );
    act(&mut copy, Action::FinishResolutionCasts);
    settle(&mut copy);
    assert_eq!(stats(&copy, cub), (3, 3));
    let instant_cast = proposed(&game, instant, CastFace::Normal);
    act(&mut game, instant_cast);
    let object = game.object_ref(spare);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay_child(&mut game);
    act(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    assert_eq!(game.object_view(spare).zone, Zone::Graveyard);
    assert_eq!(game.object_view(instant).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
}
