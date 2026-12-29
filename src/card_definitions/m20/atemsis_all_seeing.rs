pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue]))
        },
        &[Instruction::draw(2), Instruction::discard(1)],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DAMAGE_TO_OPPONENT,
        &[
            Instruction::may(2),
            Instruction::RevealHandCheckDistinctManaValues {
                minimum: 6,
                skip: 1,
            },
            Instruction::LoseGame(PlayerSet::DamagedPlayer),
        ],
    )],
    ..CardRules::EMPTY
};
