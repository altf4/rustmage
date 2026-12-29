pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::ENCHANTMENT),
        program: &[Instruction::DESTROY],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White])),
        one(TargetRule::PERMANENT),
        &[Instruction::SetColors {
            subject: Subject::Targets,
            colors: ColorValue::Fixed(colors::WHITE),
            duration: AnimationDuration::EndOfTurn,
        }],
    )],
    ..CardRules::EMPTY
};
