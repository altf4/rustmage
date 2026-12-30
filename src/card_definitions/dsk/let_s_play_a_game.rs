const DELIRIUM: StatValue = StatValue::AtLeast {
    value: &StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
    minimum: 4,
};
const SHRINK: Instruction = Instruction::grow_group(BattlefieldGroup::OPPOSING_CREATURES, -1, -1);
const DISCARD: Instruction = Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(2));
const CHANGE_LIFE: Instruction = Instruction::lose_and_gain_life(3);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted("Opposing creatures get -1/-1", &[SHRINK]),
        SpellMode::untargeted("Each opponent discards two cards", &[DISCARD]),
        SpellMode::untargeted(
            "Each opponent loses 3 life and you gain 3 life",
            &[CHANGE_LIFE],
        ),
        SpellMode::untargeted("Shrink and discard", &[SHRINK, DISCARD]),
        SpellMode::untargeted("Shrink and change life totals", &[SHRINK, CHANGE_LIFE]),
        SpellMode::untargeted("Discard and change life totals", &[DISCARD, CHANGE_LIFE]),
        SpellMode::untargeted(
            "Shrink, discard, and change life totals",
            &[SHRINK, DISCARD, CHANGE_LIFE],
        ),
    ]),
    mode_counts: Some(&[1, 1, 1, 2, 2, 2, 3]),
    extras: &CardExtras {
        cast_mode_requirements: &[(3, DELIRIUM), (4, DELIRIUM), (5, DELIRIUM), (6, DELIRIUM)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
