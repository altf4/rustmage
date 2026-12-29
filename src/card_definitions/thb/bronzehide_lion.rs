const PROTECT: ActivatedAbility = ActivatedAbility::untargeted(
    ActivationCost::mana(ManaCost::with_symbols(
        0,
        &[ChoiceColor::White, ChoiceColor::Green],
    )),
    &[Instruction::GrantKeywords {
        subject: Subject::Source,
        keywords: Keywords::INDESTRUCTIBLE,
    }],
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::ReturnSourceAsCreatureAura { activation: 1 },
    ])],
    activated: &[
        PROTECT,
        ActivatedAbility {
            program: &[Instruction::GrantKeywords {
                subject: Subject::Attached,
                keywords: Keywords::INDESTRUCTIBLE,
            }],
            ..PROTECT
        },
    ],
    extras: &CardExtras {
        self_granted_activation_templates: &[1],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
