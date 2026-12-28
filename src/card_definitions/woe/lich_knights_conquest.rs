// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::MaySacrificeAnyNumber(SacrificeFilter {
                artifact_enchantment_or_token: true,
                ..SacrificeFilter::ANY
            }),
            Instruction::ChooseGraveyardReturnCount(AmountValue::MovedCount),
        ],
    ),
    ..CardRules::EMPTY
};
