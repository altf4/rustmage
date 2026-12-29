const DELIRIUM: StatValue = StatValue::AtLeast {
    value: &StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
    minimum: 4,
};
const SHRINK: Instruction = Instruction::grow_group(BattlefieldGroup::OPPOSING_CREATURES, -1, -1);
const DISCARD: Instruction = Instruction::Discard(PlayerSet::Opponent, AmountValue::Fixed(2));
const LOSE: Instruction = Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(3));
const GAIN: Instruction = Instruction::gain_life(3);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted("Opposing creatures get -1/-1", &[SHRINK]),
        SpellMode::untargeted("Each opponent discards two cards", &[DISCARD]),
        SpellMode::untargeted(
            "Each opponent loses 3 life and you gain 3 life",
            &[LOSE, GAIN],
        ),
        SpellMode::untargeted("Shrink and discard", &[SHRINK, DISCARD]),
        SpellMode::untargeted("Shrink and change life totals", &[SHRINK, LOSE, GAIN]),
        SpellMode::untargeted("Discard and change life totals", &[DISCARD, LOSE, GAIN]),
        SpellMode::untargeted(
            "Shrink, discard, and change life totals",
            &[SHRINK, DISCARD, LOSE, GAIN],
        ),
    ]),
    mode_counts: Some(&[1, 1, 1, 2, 2, 2, 3]),
    extras: &CardExtras {
        cast_mode_requirements: &[(3, DELIRIUM), (4, DELIRIUM), (5, DELIRIUM), (6, DELIRIUM)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
