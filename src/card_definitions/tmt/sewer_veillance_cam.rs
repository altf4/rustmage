// Direct typed behavior from the pinned Oracle and complete XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::may(1), Instruction::TapOrUntap],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::may(1), Instruction::TapOrUntap],
        },
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue]))
        },
        &[Instruction::draw(2)],
    )],
    ..CardRules::EMPTY
};
