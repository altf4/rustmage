pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "Creatures you control get +1/+1 and gain trample until end of turn",
                &[Instruction::affect_group(
                    BattlefieldGroup::YOUR_CREATURES,
                    BattlefieldGroupEffect::Modify {
                        power: 1,
                        toughness: 1,
                        amount: AmountValue::Fixed(1),
                        keywords: Keywords::TRAMPLE,
                    },
                )],
            ),
            SpellMode {
                text: "Target land gains a green mana ability",
                targets: one(TargetRule::LAND),
                program: &[Instruction::GrantTargetActivationUntilEndOfTurn(0)],
            },
            SpellMode::untargeted(
                "Draw a card if you control a creature with power 3 or greater",
                &[
                    Instruction::IfAmountAtLeast {
                        value: AmountValue::GreatestCreaturePower(CreatureFilter::YOURS),
                        minimum: 3,
                        skip: 1,
                    },
                    Instruction::draw(1),
                ],
            ),
            SpellMode::untargeted("Gain 3 life", &[Instruction::gain_life(3)]),
        ])],
    )],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::colored(ChoiceColor::Green, 3),
    )])],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
