pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::Modal {
            modes: &[
                SpellMode::untargeted(
                    "3/1 Human Warrior with trample and haste",
                    &[Instruction::create_tokens(
                        Card::from_catalogue_id(10647),
                        1,
                    )],
                ),
                SpellMode::untargeted(
                    "2/1 Human Cleric with lifelink and haste",
                    &[Instruction::create_tokens(
                        Card::from_catalogue_id(10645),
                        1,
                    )],
                ),
                SpellMode::untargeted(
                    "1/2 Human Rogue with haste that deals 1 damage to any target when it enters",
                    &[Instruction::create_tokens(
                        Card::from_catalogue_id(10646),
                        1,
                    )],
                ),
            ],
            selection: ModeSelection::Random,
        }],
    )],
    ..CardRules::EMPTY
};
