// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost::mana(ManaCost::with_symbols(
            3,
            &[ChoiceColor::White, ChoiceColor::Black],
        )),
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::ExileTargetsLinkedToAbility(0),
            Instruction::IfAbilityLinkedExileCountAtLeast {
                link: 0,
                minimum: 3,
                skip: 1,
            },
            Instruction::TransformSource,
        ],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
