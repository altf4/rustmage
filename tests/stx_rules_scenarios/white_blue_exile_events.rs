use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::When {
            event: &TriggerCondition::CardsPutIntoExile,
            guard: StepGuard::YourTurn,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};
const FACE_DOWN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileEachLibraryExceptBottomFaceDown(7)],
    ),
    ..CardRules::EMPTY
};
const HAND: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileFromHand,
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 0,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 1,
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};
const COUNTER_EXILE: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Spell), &[Instruction::CounterExile]),
    ..CardRules::EMPTY
};
const TOKEN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(5324),
            amount: 1,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};
const EXILE: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Exile]),
    ..CardRules::EMPTY
};

#[test]
fn hidden_library_batch_is_one_own_turn_event_and_neither_seat_learns_the_hidden_cards() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &OBSERVER), (Card::Shock, &FACE_DOWN)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let first = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let opposing = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    let secret = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Library);
    let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    let before = game.snapshot();
    let pass = game
        .legal_actions()
        .iter()
        .position(|a| a == &Action::Pass)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(p.other(), indexed.revision(), pass)
        .unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].source.unwrap().id, first);
    assert!(game.exiled_face_down(game.object_ref(secret)));
    for viewer in [p, p.other()] {
        let view = game.observe(viewer);
        assert!(view.objects.iter().all(|obj| obj.id != secret));
    }
    settle(&mut game);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(opposing, CounterKind::PlusOne), 0);
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.object_view(secret).zone, Zone::Library);
}

#[test]
fn exiling_an_opponents_spell_or_a_hand_card_uses_the_same_source_limit_but_a_token_does_not() {
    let opt = Card::from_name("Opt").unwrap();
    let counter = Card::from_name("Negate").unwrap();
    let maker = Card::from_name("Giant Growth").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &OBSERVER),
        (opt, &HAND),
        (Card::Shock, &EXILE),
        (counter, &COUNTER_EXILE),
        (maker, &TOKEN),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let observer = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let make = spawn(&mut game, p, maker, Zone::Hand);
    let exile = spawn(&mut game, p, Card::Shock, Zone::Hand);
    let hand = spawn(&mut game, p, opt, Zone::Hand);
    let from_hand = spawn(&mut game, p, Card::Forest, Zone::Hand);
    let enemy_spell = spawn(&mut game, p.other(), maker, Zone::Hand);
    let counter = spawn(&mut game, p, counter, Zone::Hand);
    cast(&mut game, make, None);
    settle(&mut game);
    let token = game
        .state
        .objects
        .iter()
        .position(|o| o.zone == Zone::Battlefield && o.is_token())
        .unwrap() as CardId;
    cast(&mut game, exile, Some(Target::Card(token)));
    settle(&mut game);
    assert_eq!(game.counter_count(observer, CounterKind::PlusOne), 0);
    let before_hand = game.snapshot();
    cast(&mut game, hand, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let selected = game.object_ref(from_hand);
    act(
        &mut game,
        Action::SelectResolutionExile { object: selected },
    );
    settle(&mut game);
    assert_eq!(game.object_view(from_hand).zone, Zone::Exile);
    assert_eq!(game.counter_count(observer, CounterKind::PlusOne), 1);
    for already_used in [true, false] {
        if !already_used {
            game.restore(&before_hand).unwrap();
        }
        act(&mut game, Action::Pass);
        cast(&mut game, enemy_spell, None);
        if game.actor() != Some(p) {
            act(&mut game, Action::Pass);
        }
        cast(&mut game, counter, Some(Target::Spell(enemy_spell)));
        settle(&mut game);
        assert_eq!(game.object_view(enemy_spell).zone, Zone::Exile);
        assert_eq!(game.counter_count(observer, CounterKind::PlusOne), 1);
    }
}
