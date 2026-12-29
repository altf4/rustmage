pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::may(1), Instruction::Untap(Subject::Targets)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White])),
        &[Instruction::grow(Subject::Source, 0, 1)],
    )],
    ..CardRules::EMPTY
};
