// Complete printed behavior reviewed against full pinned Oracle and XMage bodies.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility {
            exhaust: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
                &[
                    Instruction::grant_group(
                        BattlefieldGroup::YOUR_OTHER_CREATURES,
                        Keywords::HASTE,
                    ),
                    Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                ],
            )
        },
        ActivatedAbility {
            exhaust: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red])),
                &[Instruction::create_tokens(Card(5279), 1)],
            )
        },
    ],
    extras: &CardExtras {
        exhaust_mask: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
