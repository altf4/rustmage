pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(8)),
        one(TargetRule::your_permanent(LAND_KIND)),
        &[
            Instruction::Untap(Subject::Targets),
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((8, 8)),
                    keywords: Keywords::HASTE.union(Keywords::TRAMPLE),
                    duration: AnimationDuration::EndOfTurn,
                },
            ),
        ],
    )],
    ..CardRules::EMPTY
};
