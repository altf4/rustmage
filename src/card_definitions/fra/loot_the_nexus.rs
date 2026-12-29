// Direct Oracle and pinned XMage rules; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::DistinctCreaturePowers,
    )])],
    ..CardRules::EMPTY
};
