// Complete Oracle behavior, checked against pinned XMage.
const LAND_NAMES: StatValue = StatValue::DistinctNames(CountFilter::controlled(LAND_KIND));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_FIRST_MAIN,
        &[
            Instruction::draw(1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(LAND_NAMES),
                minimum: 5,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::discard(1),
        ],
    )],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(LAND_NAMES, 7),
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(6, &[ChoiceColor::Blue])),
            &[Instruction::SetBaseStatsPermanent {
                subject: Subject::Source,
                power: Some(7),
                toughness: Some(9),
            }],
        )
    }],
    ..CardRules::EMPTY
};
