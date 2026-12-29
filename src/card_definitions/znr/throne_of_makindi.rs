const TAP: ActivationCost = ActivationCost::TAP;
const BASE: ActivatedAbility =
    ActivatedAbility::untargeted(TAP, &[Instruction::AddMana(ManaProduction::colorless(1))]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        BASE,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                ..TAP
            },
            program: &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Charge,
                1,
            )],
            ..BASE
        },
        ActivatedAbility {
            cost: ActivationCost {
                remove: Some((Some(CounterKind::Charge), 1)),
                ..TAP
            },
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::any_color(2),
                quality: &ManaQuality::restricted(ManaRestriction::KickedSpell),
            })],
            ..BASE
        },
    ],
    ..CardRules::EMPTY
};
