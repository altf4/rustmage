// Complete Oracle/XMage: successful exact entrants form the delayed sacrifice group.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ReturnGraveyardWithDelayedSacrifice(SearchFilter::AnyOf(&[
                SearchFilter::Subtype("Mount"),
                SearchFilter::Subtype("Vehicle"),
            ])),
            Instruction::AnimatePermanentGroup {
                filters: &[BattlefieldFilter {
                    subtype: Some("Vehicle"),
                    ..BattlefieldFilter::YOURS
                }],
                spec: AnimationSpec::artifact(AnimationDuration::EndOfTurn),
            },
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::HASTE),
        ],
    ),
    ..CardRules::EMPTY
};
