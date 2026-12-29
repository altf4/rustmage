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
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..TAP_MANA
        },
        ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(generic(2))
            },
            program: &[Instruction::draw(1)],
            ..TAP_MANA
        },
    ],
    ..CardRules::EMPTY
};
