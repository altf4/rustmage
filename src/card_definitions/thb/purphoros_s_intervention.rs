use crate::engine::temporary_tokens::TokenCleanup;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Create an X/1 red Elemental creature token with trample and haste. Sacrifice it at the beginning of the next end step.",
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateSizedTokenThenCleanup {
                token: Card::from_catalogue_id(10349),
                power: AmountValue::ChosenX,
                toughness: 1,
                cleanup: TokenCleanup::NextEndStepSacrifice,
            }],
        },
        SpellMode {
            text: "Purphoros's Intervention deals twice X damage to target creature or planeswalker.",
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::Damage(AmountValue::Multiple {
                value: &AmountValue::ChosenX,
                factor: 2,
            })],
        },
    ]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
