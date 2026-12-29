const TAP_MANA: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        TAP_MANA,
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(1),
                    filter: SacrificeFilter::OTHER_CREATURE,
                }),
                ..TAP_MANA.cost
            },
            program: &[Instruction::AddMana(ManaProduction::Choice {
                mask: 31,
                amount: 1,
            })],
            ..TAP_MANA
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::draw(1)],
            ..TAP_MANA
        },
    ],
    ..CardRules::EMPTY
};
