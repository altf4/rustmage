pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue; 2])),
        &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
    )],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter::YOUR_CREATURE],
            optional: true,
        }),
        entry_copy_options: Some(&EntryCopyOptions {
            exceptions: CopyExceptions {
                added_activation: Some((
                    RetainedCopyActivation {
                        definition: Card(19383),
                        ability: 0,
                    },
                    1,
                )),
                ..CopyExceptions::NONE
            },
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
