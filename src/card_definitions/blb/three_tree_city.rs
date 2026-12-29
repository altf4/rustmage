const TAP: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                ..TAP.cost
            },
            program: &[Instruction::AddMana(ManaProduction::ChoiceStat {
                colors: colors::ALL,
                amount: &StatValue::CreaturesOfChosenType,
            })],
            ..TAP
        },
    ],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CreatureType),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
