pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::RevealTargetHandExileLinkedForReturn],
        },
        // The leave trigger can resolve before the entry trigger has exiled a card.
        TriggeredAbility::untargeted(
            TriggerCondition::SelfLeaves,
            &[Instruction::ReturnLinkedExileToHand],
        ),
    ],
    ..CardRules::EMPTY
};
