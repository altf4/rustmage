// Complete typed behavior from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::CommittedCrime),
            &[Instruction::surveil(2)],
        ),
    ],
    ..CardRules::EMPTY
};
