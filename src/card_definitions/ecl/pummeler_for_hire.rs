// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::REACH.union(Keywords::VIGILANCE),
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::enters(&[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::GreatestCreaturePower(CreatureFilter::YOURS.with_subtype("Giant")),
        )]),
    ],
    ..CardRules::EMPTY
};
