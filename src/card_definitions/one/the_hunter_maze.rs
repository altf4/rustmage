const GREEN: [u32; 6] = [0, 0, 0, 0, 1, 0];
const TAP: ActivatedAbility =
    ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Fixed(GREEN))]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        TAP,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost {
                generic: 1,
                colored: GREEN,
            })
            .with_self_sacrifice(),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
