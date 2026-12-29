// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(
                &[BattlefieldFilter::ARTIFACT],
                BattlefieldGroupEffect::Destroy,
            ),
            Instruction::damage_group(
                &[BattlefieldFilter::CREATURE],
                AmountValue::Stat(StatValue::ArtifactsPutIntoGraveyardsFromBattlefieldThisTurn),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
