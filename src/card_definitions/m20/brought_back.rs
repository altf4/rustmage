pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::Object {
                        zone: TargetZone::Graveyard,
                        kinds: 0,
                        relation: 0,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                    predicate: &TargetPredicate::Permanent,
                },
                predicate: &TargetPredicate::EnteredGraveyardFromBattlefieldThisTurn,
            },
            min: 0,
            max: 2,
        }),
        &[Instruction::ReturnTargets(ReturnSpec::OWNER.tapped())],
    ),
    ..CardRules::EMPTY
};
