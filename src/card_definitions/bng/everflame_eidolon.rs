pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::RED),
        &[
            // Resolve against the Eidolon's form at that time.
            Instruction::IfSourceSubtype {
                subtype: "Aura",
                skip: 2,
            },
            Instruction::grow(Subject::Attached, 1, 0),
            Instruction::Skip(1),
            Instruction::grow(Subject::Source, 1, 0),
        ],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 1)],
    }],
    extras: &CardExtras {
        bestow: Some((Card(19603), ManaCost::with_symbols(2, &[ChoiceColor::Red]))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
