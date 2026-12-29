pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::ward::<2>()],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(
            1,
            &[ChoiceColor::White, ChoiceColor::Blue],
        )),
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            other: true,
            ..ObjectTarget::YOURS
        })),
        &[Instruction::BlinkUntilEndStep { under_owner: true }],
    )],
    ..CardRules::EMPTY
};
