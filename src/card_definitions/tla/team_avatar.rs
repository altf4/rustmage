// Direct typed behavior from the pinned Oracle and XMage sources.
const CREATURE_COUNT: AmountValue =
    AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND)));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledCreatureAttacksAlone,
        &[Instruction::Grow {
            subject: Subject::Entering,
            amount: CREATURE_COUNT,
            power: 1,
            toughness: 1,
        }],
    )],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::damage_amount(CREATURE_COUNT)],
        )
    }],
    ..CardRules::EMPTY
};
