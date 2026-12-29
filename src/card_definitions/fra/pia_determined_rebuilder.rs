// Directly authored from pinned Oracle and XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5266),
        1,
    )])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Red])),
        one(TargetRule::CREATURE),
        &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::Stat(StatValue::Count(CountFilter::controlled(ARTIFACT_KIND))),
            power: 1,
            toughness: 0,
        }],
    )],
    ..CardRules::EMPTY
};
