pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::MUTATE
        .union(Keywords::REACH)
        .union(Keywords::TRAMPLE),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[ManaCost {
                generic: 1,
                colored: [0, 0, 0, 0, 2, 0],
            }],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: one(TargetRule::opposing_permanent(
            ARTIFACT_KIND | ENCHANTMENT_KIND,
        )),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
