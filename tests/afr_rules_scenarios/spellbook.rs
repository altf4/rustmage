//! Target movement, linked cards and casting prices follow the resolving source incarnation.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*, rng::Rng};

const ONE: ManaCost = ManaCost {
    generic: 1,
    ..ManaCost::ZERO
};
const GRAVE_SPELL: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 12,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const BOOK: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        sorcery: true,
        once_per_turn: false,
        targets: TargetPlan::Single(TargetSpec::one(GRAVE_SPELL)),
        program: &[
            Instruction::ExileTargetForLinkedCopy,
            Instruction::RollDice(DiceRollSpec::D20),
            Instruction::IfDieResult {
                minimum: 1,
                maximum: 9,
                skip: 1,
            },
            Instruction::CopyRememberedCardMayCast { alternative: None },
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 19,
                skip: 1,
            },
            Instruction::CopyRememberedCardMayCast {
                alternative: Some(ONE),
            },
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 1,
            },
            Instruction::CopyLinkedExileCardsCastFree,
        ],
    }],
    ..CardRules::EMPTY
};
fn book_action(g: &Game, source: CardId, target: CardId) -> Option<Action> {
    g.legal_actions().into_iter().find(|a|matches!(a,Action::Activate{card,ability:0,target:Some(Target::Card(id)),..} if *card==source && *id==target))
}
fn activate(g: &mut Game, source: CardId, target: CardId) {
    if let Some(direct) = book_action(g, source, target) {
        act(g, direct);
    } else {
        act(
            g,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            g,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(g, Action::FinishTargets);
        }
        if g.state.announcing.is_some() {
            pay(g);
        }
    }
}
fn resolve(g: &mut Game, seed: u64) {
    g.state.rng = Rng(seed);
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn copies(g: &Game) -> Vec<ObjectRef> {
    g.state
        .resolution_free_casts
        .as_ref()
        .unwrap()
        .remaining
        .clone()
}
fn cast_copy(copy: ObjectRef) -> Action {
    Action::CastExiledDuringResolution {
        object: copy,
        face: CastFace::Normal,
    }
}

#[test]
fn die_controls_the_exact_copy_price_and_ordinary_targeting_and_x_costs_still_apply() {
    let _rules = fixture_rules::activate(&[(Card::Plains, &BOOK)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let source = spawn(&mut root, p, Card::Plains, Zone::Battlefield);
    let original = put(&mut root, p.other(), "Exsanguinate", Zone::Graveyard);
    let bystander = put(&mut root, p, "Exsanguinate", Zone::Graveyard);
    let mut off = root.clone();
    off.state.step = Step::Upkeep;
    assert!(book_action(&off, source, original).is_none());
    reject(
        &mut off,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    activate(&mut root, source, original);
    let save = root.snapshot();
    let mut normal = root.clone();
    let mut flat = root.clone();
    drop(root);
    resolve(&mut normal, 20); // natural 5
    resolve(&mut flat, 26); // natural 15
    assert_eq!(normal.object_view(original).zone, Zone::Exile);
    assert_eq!(flat.object_view(bystander).zone, Zone::Graveyard);
    let copy = copies(&normal)[0];
    assert_ne!(copy.card, original);
    assert_eq!(normal.object_view(copy.card).owner, p);
    let not_copy = cast_copy(normal.object_ref(original));
    reject(&mut normal, not_copy);
    let action = cast_copy(copy);
    let start = normal.snapshot();
    let mut indexed = normal.clone();
    let index = normal
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut normal, action.clone());
    assert_eq!(normal.snapshot(), indexed.snapshot());
    act(&mut normal, Action::ChooseX { value: 3 });
    pay(&mut normal);
    let packet = normal.state.stack.last().unwrap();
    assert_eq!(packet.cast.unwrap().method, CastMethod::Normal);
    assert_eq!(packet.cast.unwrap().payment.iter().sum::<u32>(), 5);
    indexed.restore(&start).unwrap();
    act(&mut indexed, Action::FinishResolutionCasts);
    assert_eq!(indexed.object_view(copy.card).zone, Zone::Outside);
    assert_eq!(indexed.object_view(original).zone, Zone::Exile);

    let mid = cast_copy(copies(&flat)[0]);
    let mut broke = flat.clone();
    broke.state.players[p.index()].mana = [0; 6];
    reject(&mut broke, mid.clone());
    flat.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut flat, mid);
    reject(&mut flat, Action::ChooseX { value: 1 });
    pay(&mut flat);
    let packet = flat.state.stack.last().unwrap();
    assert_eq!(packet.x, Some(0));
    assert_eq!(
        packet.cast.unwrap().method,
        CastMethod::ResolutionAlternative
    );
    assert_eq!(packet.cast.unwrap().payment, [0, 0, 0, 0, 0, 1]);
    act(&mut flat, Action::FinishResolutionCasts);
    settle(&mut flat);

    flat.restore(&save).unwrap();
    flat.move_object(original, Zone::Hand);
    flat.move_object(original, Zone::Graveyard);
    let rng = flat.state.rng;
    act(&mut flat, Action::Pass);
    act(&mut flat, Action::Pass);
    assert_eq!(flat.state.rng, rng);
    assert!(flat.state.resolution_free_casts.is_none());
}

#[test]
fn high_roll_copies_each_still_exiled_card_linked_to_the_old_source_and_allows_any_subset() {
    let _rules = fixture_rules::activate(&[(Card::Plains, &BOOK)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let book = spawn(&mut g, p, Card::Plains, Zone::Battlefield);
    let other = spawn(&mut g, p, Card::Plains, Zone::Battlefield);
    let a = put(&mut g, p.other(), "Divination", Zone::Graveyard);
    let b = put(&mut g, p, "Exsanguinate", Zone::Graveyard);
    let c = put(&mut g, p.other(), "Shock", Zone::Graveyard);
    let separate = put(&mut g, p, "Negate", Zone::Graveyard);
    for (source, card) in [(book, a), (book, c), (other, separate)] {
        g.state.objects[source as usize].tapped = false;
        activate(&mut g, source, card);
        resolve(&mut g, 20);
        act(&mut g, Action::FinishResolutionCasts);
    }
    g.move_object(c, Zone::Graveyard);
    g.move_object(c, Zone::Exile);
    let old = g.object_ref(book);
    g.state.objects[book as usize].tapped = false;
    activate(&mut g, book, b);
    g.move_object(book, Zone::Hand);
    g.move_object(book, Zone::Battlefield);
    resolve(&mut g, 17); // natural 20
    let offers = copies(&g);
    assert_eq!(offers.len(), 2);
    let first = *offers
        .iter()
        .find(|o| g.object_view(o.card).card == Card::Divination)
        .unwrap();
    let second = *offers
        .iter()
        .find(|o| g.object_view(o.card).card == g.object_view(b).card)
        .unwrap();
    let checkpoint = g.snapshot();
    let mut reverse = g.clone();
    for (game, order) in [(&mut g, [first, second]), (&mut reverse, [second, first])] {
        game.state.players[p.index()].mana = [0; 6];
        for card in order {
            act(game, cast_copy(card));
            pay(game);
            assert_eq!(
                game.state.stack.last().unwrap().cast.unwrap().payment,
                [0; 6]
            );
        }
        act(game, Action::FinishResolutionCasts);
        settle(game);
    }
    g.restore(&checkpoint).unwrap();
    act(&mut g, cast_copy(second));
    pay(&mut g);
    act(&mut g, Action::FinishResolutionCasts);
    settle(&mut g);
    for id in [a, b, c, separate] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(g.object_view(first.card).zone, Zone::Outside);
    assert_ne!(g.object_ref(book), old);
    let fresh = put(&mut g, p, "Shock", Zone::Graveyard);
    activate(&mut g, book, fresh);
    resolve(&mut g, 17);
    assert_eq!(copies(&g).len(), 1);
}

#[test]
fn prevented_exile_can_copy_the_original_from_its_public_zone_but_adds_no_link() {
    let _rules = fixture_rules::activate(&[(Card::Plains, &BOOK)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let book = spawn(&mut g, p, Card::Plains, Zone::Battlefield);
    let target = put(&mut g, p.other(), "Divination", Zone::Graveyard);
    activate(&mut g, book, target);
    struct Clear;
    impl Drop for Clear {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|cell| cell.set(None));
        }
    }
    let _clear = Clear;
    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|cell| cell.set(Some(g.object_ref(target))));
    resolve(&mut g, 26);
    let copy = copies(&g)[0];
    assert_eq!(g.object_view(target).zone, Zone::Graveyard);
    assert_eq!(g.object_view(copy.card).zone, Zone::Graveyard);
    assert!(g.legal_actions().contains(&cast_copy(copy)));
    assert!(
        g.linked_exile_for_origin(g.object_ref(book), None)
            .is_empty()
    );
}
