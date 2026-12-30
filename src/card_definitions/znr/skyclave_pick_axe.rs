const OWN_CREATURE: TargetPlan = one(TargetRule::YOUR_CREATURE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: OWN_CREATURE,
            program: &[Instruction::AttachSource],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::LANDFALL,
            &[Instruction::grow(Subject::Attached, 2, 2)],
        ),
    ],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
            OWN_CREATURE,
            &[Instruction::Equip(EquipMode::Standard)],
        )
    }],
    ..CardRules::EMPTY
};
