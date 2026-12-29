// Oracle and pinned XMage reviewed. Federation excludes Borg creature types.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(6013),
        1,
    )])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green]))
            },
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Stat(StatValue::DistinctControlledCreatureTypesExcept("Borg")),
                power: 1,
                toughness: 1,
            }],
        )
    }],
    ..CardRules::EMPTY
};
