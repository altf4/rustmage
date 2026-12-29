const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrAttacks,
            &[
                Instruction::draw(1),
                Instruction::MayDiscardMatchingReflexive {
                    filter: SearchFilter::Land,
                    ability: 1,
                },
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage_amount(AmountValue::Multiple {
                value: &AmountValue::ReflexiveTargetLimit,
                factor: 2,
            })],
        },
    ],
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
        program: &[Instruction::PutSourceInLibrary {
            origin: crate::engine::Zone::Battlefield,
            position: LibraryPosition::FromTop(3),
        }],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
