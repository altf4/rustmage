// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            usize::MAX,
            TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any),
        ),
        &[
            Instruction::TargetsExactlyX,
            Instruction::ExileGraveyardTargetsCopyUntilOwnEndStep,
        ],
    ),
    extras: &CardExtras {
        waterbend_additional: Some(WaterbendAdditional::RequiredX),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
