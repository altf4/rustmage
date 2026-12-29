// Direct typed behavior from the pinned Oracle and complete XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5277), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfLeaves,
            &[Instruction::create_tokens(Card(5277), 1)],
        ),
    ],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Red]))
        },
        one(TargetRule::CREATURE),
        &[Instruction::damage(3)],
    )],
    ..CardRules::EMPTY
};
