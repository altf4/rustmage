// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::graveyard(
            CREATURE_KIND,
            TargetRelation::Opponent,
        )),
        &[
            Instruction::ReturnGraveyardTargetsWithTemporaryStatsHasteAndDelayedSacrifice(Stats {
                power: 2,
                toughness: 0,
            }),
        ],
    ),
    ..CardRules::EMPTY
};
