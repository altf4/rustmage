// Direct typed behavior from the pinned Oracle and XMage sources.
const TAP: ActivatedAbility = ActivatedAbility::tap(&[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::colorless(1))],
            ..TAP
        },
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::any_color(1),
                quality: &ManaQuality::restricted(ManaRestriction::SubtypeSpellOrActivation(
                    "Ally",
                )),
            })],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 5,
                mana_component: true,
                ..TAP.cost
            },
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5272), 1)],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
