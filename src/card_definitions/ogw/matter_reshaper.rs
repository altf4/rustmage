pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::RevealTopMayDeployPermanent { maximum: 3 },
    ])],
    ..CardRules::EMPTY
};
