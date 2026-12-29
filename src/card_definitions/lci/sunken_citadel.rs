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
                production: &ManaProduction::ChosenColorAmount(2),
                quality: &ManaQuality {
                    restriction: ManaRestriction::LandActivation,
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            })],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
