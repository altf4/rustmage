use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

pub(super) const COST: ManaCost = ManaCost::with_symbols(4, &[ChoiceColor::Blue]);

const COUNTERS: Instruction = Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3);
const ANIMATE: Instruction = Instruction::animate(Subject::Targets, &AwakenSpec::LAND_FORM);

pub(super) const TARGETED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        awaken: Some(&AwakenSpec {
            mana: COST,
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                AwakenSpec::LAND_TARGET,
            ]),
            program: &[
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                COUNTERS,
                ANIMATE,
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(super) fn announce_awaken(game: &Game, card: CardId, origin: PaidCastOrigin) -> Action {
    Action::AnnouncePrintedManaAlternative {
        object: game.object_ref(card),
        face: CastFace::Normal,
        cost: COST,
        flash_surcharge: false,
        origin,
    }
}
