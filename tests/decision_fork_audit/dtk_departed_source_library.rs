use super::*;

const RETURN: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainControl {
                subject: Subject::Source,
                controller: PlayerSet::Opponent,
            }],
        },
        TriggeredAbility::dies(&[
            Instruction::may(1),
            Instruction::ChooseDepartedSourceLibraryPosition,
        ]),
    ],
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    let mut trial = Deal::new(&["Grizzly Bears", "Shock"])
        .rules("Grizzly Bears", &RETURN)
        .start(audit);
    let card = trial.id("Grizzly Bears");
    trial.resolve("Grizzly Bears");
    trial.pass();
    assert_eq!(trial.game().object_view(card).controller, P1);
    trial.cast("Shock", Some(Target::Card(card)));
    trial.pass();
    let graveyard = trial.game().object_ref(card);
    assert_eq!(trial.game().object_view(card).zone, Zone::Graveyard);
    trial.pass();
    assert_eq!(trial.kind(), K::EffectOptional);
    assert_eq!(trial.game().actor(), Some(P1));
    trial.act(Action::ChooseOptional { accept: true });
    assert_eq!(trial.kind(), K::TargetLibrary);
    assert_eq!(trial.game().actor(), Some(P1));
    assert_eq!(
        trial.game().observe(P1).target_library.unwrap().target,
        graveyard
    );
    assert!(trial.game().observe(P0).target_library.is_none());
    trial.act(Action::ChooseLibraryDestination {
        object: graveyard,
        destination: LibraryDestination::Bottom,
    });
    assert_eq!(
        trial.game().state.players[P0.index()].library.first(),
        Some(&card)
    );
    assert!(trial.game().observe(P1).last_target_library_move.is_none());
}
