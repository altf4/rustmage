// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CreaturesAttackYou,
        &[Instruction::GrowDeclaredAttackers {
            power: -1,
            toughness: 0,
            keywords: Keywords::NONE,
        }],
    )],
    activated: &[ActivatedAbility {
        exhaust: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Blue; 2])),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                3,
            )],
        )
    }],
    extras: &CardExtras {
        exhaust_mask: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
