// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card::from_catalogue_id(5676),
        2,
    )])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        one(TargetRule::Filtered {
            base: &TargetRule::YOUR_CREATURE,
            predicate: &TargetPredicate::Nonlegendary,
        }),
        &[Instruction::ExileTargetAndCopyToSubtypeUntilEndStep { subtype: "Shard" }],
    )],
    ..CardRules::EMPTY
};
