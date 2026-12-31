use super::*;

const GRAVEYARD_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::PermanentYouControlTurnedFaceUp,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::MayReturnGraveyardSourceFaceUpOrDown],
    }],
    ..CardRules::EMPTY
};

const SETUP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::mill(PlayerSet::Controller, 1),
            Instruction::ManifestLibraryTop,
        ],
    ),
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    for face_down in [false, true] {
        let mut t = Deal::new(&["Opt"])
            .top(&["Grizzly Bears", "Hill Giant"])
            .rules("Opt", &SETUP)
            .rules("Grizzly Bears", &GRAVEYARD_OBSERVER)
            .start(audit);
        t.resolve("Opt");
        let down = t.game().observe(P0).face_down_permanents[0].object;
        t.pick(|action| matches!(action, Action::BeginFaceUp { object, .. } if *object == down));
        t.pick(|action| matches!(action, Action::PayFaceUp { .. }));
        t.pass();
        assert_eq!(t.kind(), K::EffectChoice);
        let view = t.game().observe(P1).effect_choice.unwrap();
        assert_eq!(
            view.kind,
            EffectChoiceKind::ReturnGraveyardSourceFaceUpOrDown
        );
        let exact = view.candidates[0];
        t.act(Action::ChooseGraveyardSourceReturn { face_down });
        let new = t.game().object_ref(exact.card);
        assert_ne!(new, exact);
        assert_eq!(t.game().object_view(new.card).zone, Zone::Battlefield);
        assert_eq!(t.game().is_face_down(new), face_down);
    }
}
