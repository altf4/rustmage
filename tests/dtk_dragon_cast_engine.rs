use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const QUALIFICATION: CardExtras = CardExtras {
    cast_controlled_subtype: Some("Dragon"),
    reveal_hand_subtype_or_pay: Some(RevealHandSubtypeCost {
        subtype: "Dragon",
        fallback_generic: 0,
    }),
    ..CardExtras::EMPTY
};

const SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfCastWithRevealedOrControlledSubtype { skip: 1 },
            Instruction::gain_life(1),
        ],
    ),
    extras: &QUALIFICATION,
    ..CardRules::EMPTY
};

const PROTECTED_SPELL: CardRules = CardRules {
    extras: &CardExtras {
        uncounterable_if_cast_with_revealed_or_controlled_subtype: true,
        ..QUALIFICATION
    },
    ..SPELL
};

const ENTRY_TRIGGER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersIfCastWithRevealedOrControlledSubtype,
        &[Instruction::gain_life(1)],
    )],
    extras: &QUALIFICATION,
    ..CardRules::EMPTY
};

const ENTRY_COUNTERS: CardRules = CardRules {
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::IfCastWithRevealedOrControlledSubtype(1),
        }],
        ..QUALIFICATION
    },
    ..ENTRY_TRIGGER
};

fn cast_qualified(game: &mut Game, spell: CardId, reveal: Option<CardId>) {
    act(game, Action::AnnounceCast { card: spell });
    act(
        game,
        Action::ChooseCastBehold {
            pay: reveal.is_some(),
        },
    );
    pay(game);
    if let Some(id) = reveal {
        choose(game, |action| {
            matches!(action, Action::ChooseCastCost { .. })
        });
        let object = game.object_ref(id);
        let owner = game.actor().unwrap();
        let opponent = owner.other();
        assert_eq!(
            game.observe(owner).behold_cost.unwrap().candidates,
            [object]
        );
        assert!(game.observe(opponent).behold_cost.is_none());
        assert!(!game.observe(opponent).known_hand.contains(&object));
        let action = Action::ChooseBeholdCost { object };
        let index = game
            .legal_actions()
            .iter()
            .position(|row| *row == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(owner, game.revision(), index).unwrap();
        act(game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert!(game.observe(opponent).known_hand.contains(&object));
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
}

#[test]
fn subtype_bonus_samples_the_caster_at_cast_and_copies_only_the_paid_reveal() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SPELL)]);
    let player = Player::P0;
    for (controls_dragon, reveal_dragon) in
        [(false, false), (false, true), (true, false), (true, true)]
    {
        let mut game = scenario(player);
        let controller_witness =
            controls_dragon.then(|| put(&mut game, player, "Shivan Dragon", Zone::Battlefield));
        let hand_witness = put(&mut game, player, "Shivan Dragon", Zone::Hand);
        put(&mut game, player, "Mountain", Zone::Hand);
        put(
            &mut game,
            player.other(),
            "Shivan Dragon",
            Zone::Battlefield,
        );
        let copy = put(&mut game, player, "Teach by Example", Zone::Hand);
        cast(&mut game, copy, None);
        settle(&mut game);
        let spell = spawn(&mut game, player, spell, Zone::Hand);
        cast_qualified(&mut game, spell, reveal_dragon.then_some(hand_witness));
        assert_eq!(
            game.observe(player.other())
                .known_hand
                .contains(&game.object_ref(hand_witness)),
            reveal_dragon
        );
        if let Some(witness) = controller_witness {
            game.move_object(witness, Zone::Graveyard);
        } else {
            put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].life,
            20 + i128::from(controls_dragon || reveal_dragon) + i128::from(reveal_dragon)
        );
    }
}

#[test]
fn a_qualified_spell_remains_targetable_but_cannot_be_countered() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &PROTECTED_SPELL)]);
    let player = Player::P1;
    for controls_dragon in [false, true] {
        let mut game = scenario(player);
        if controls_dragon {
            put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
        }
        let spell = spawn(&mut game, player, spell, Zone::Hand);
        let answer = put(&mut game, player.other(), "Counterspell", Zone::Hand);
        cast_qualified(&mut game, spell, None);
        act(&mut game, Action::Pass);
        cast(&mut game, answer, Some(Target::Spell(spell)));
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].life,
            20 + i128::from(controls_dragon)
        );
        assert_eq!(game.object_view(answer).zone, Zone::Graveyard);
    }
}

#[test]
fn exact_entry_recognizes_control_or_reveal_and_blink_erases_the_receipt() {
    let creature = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(creature, &ENTRY_TRIGGER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let witness = put(&mut game, player, "Shivan Dragon", Zone::Hand);
    let object = spawn(&mut game, player, creature, Zone::Hand);
    cast_qualified(&mut game, object, Some(witness));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 21);
    let entry = game.object_ref(object);
    let blink = put(&mut game, player, "Cloudshift", Zone::Hand);
    cast(&mut game, blink, Some(Target::Card(object)));
    settle(&mut game);
    assert!(game.on_battlefield(object));
    assert_ne!(game.object_ref(object), entry);
    assert_eq!(game.state.players[player.index()].life, 21);
}

#[test]
fn entry_counters_use_the_stack_copy_choices_and_normal_counter_replacements() {
    let creature = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(creature, &ENTRY_COUNTERS)]);
    let player = Player::P1;
    for reveal in [false, true] {
        let mut game = scenario(player);
        put(&mut game, player, "Doubling Season", Zone::Battlefield);
        put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
        let witness = put(&mut game, player, "Shivan Dragon", Zone::Hand);
        let object = spawn(&mut game, player, creature, Zone::Hand);
        cast_qualified(&mut game, object, reveal.then_some(witness));
        let copy = put(&mut game, player, "Double Major", Zone::Hand);
        cast(&mut game, copy, Some(Target::Spell(object)));
        settle(&mut game);
        let copied = game.controlled_token_ids(player).next().unwrap();
        assert_eq!(game.counter_count(object, CounterKind::PlusOne), 2);
        assert_eq!(
            game.counter_count(copied, CounterKind::PlusOne),
            if reveal { 2 } else { 0 }
        );
        assert!(!game.state.objects[copied as usize].entered_from_cast_spell);
        assert_eq!(
            game.state.players[player.index()].life,
            21 + i128::from(reveal)
        );
    }
}
