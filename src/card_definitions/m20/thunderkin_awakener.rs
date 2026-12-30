const ELEMENTAL: TargetRule = TargetRule::Filtered {
    base: &TargetRule::in_your_graveyard(CREATURE_KIND),
    predicate: &TargetPredicate::Subtype("Elemental"),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &ELEMENTAL,
            predicate: &TargetPredicate::ToughnessLessThanSourceToughness,
        }),
        program: &[Instruction::ReturnTargetTappedAttackingWithDelayedSacrifice],
    }],
    ..CardRules::EMPTY
};
