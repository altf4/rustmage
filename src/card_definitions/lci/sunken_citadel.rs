const TAP: ActivatedAbility = ActivatedAbility::TAP_CHOSEN_COLOR;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::Color),
        ..CardExtras::EMPTY
    },
    activated: &[
        TAP,
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::ChosenColor(2),
                quality: &ManaQuality::restricted(ManaRestriction::LandActivation),
            })],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
