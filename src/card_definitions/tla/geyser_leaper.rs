// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(4)),
        &[
            Instruction::WaterbendCost(4),
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    )],
    ..CardRules::EMPTY
};
