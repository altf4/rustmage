use rustmage_core::cards::{
    authored::{CardExtras, CardRules},
    *,
};

pub const COPY: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::BLUE),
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
                        definition: Card::HillGiant,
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
