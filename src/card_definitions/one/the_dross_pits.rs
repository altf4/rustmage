const BLACK: [u32; 6] = [0, 0, 1, 0, 0, 0];
const TAP: ActivatedAbility =
    ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Fixed(BLACK))]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        TAP,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost {
                generic: 1,
                colored: BLACK,
            })
            .with_self_sacrifice(),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
