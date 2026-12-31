// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::RevealTargetHandMayDiscardNonland { skip_if_chosen: 1 },
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(2)),
        ],
    ),
    ..CardRules::EMPTY
};
