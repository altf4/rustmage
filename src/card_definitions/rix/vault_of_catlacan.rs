// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
const ARTIFACTS: StatValue = StatValue::Count(CountFilter::controlled(ARTIFACT_KIND));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::TAP,
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost::TAP,
            program: &[Instruction::AddMana(ManaProduction::ChoiceStat {
                colors: colors::BLUE,
                amount: &ARTIFACTS,
            })],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
