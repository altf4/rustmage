use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const fn ability(guard: ActivationGuard, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        guard,
        program,
        exhaust: false,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        sorcery: false,
        once_per_turn: false,
    }
}
const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::DEFENDER,
    activated: &[
        ability(
            ActivationGuard::Always,
            &[
                Instruction::RemoveKeywordsForIncarnation {
                    subject: Subject::Source,
                    keywords: Keywords::DEFENDER,
                },
                Instruction::GrantKeywordsForIncarnation {
                    subject: Subject::Source,
                    keywords: Keywords::CANT_BE_BLOCKED,
                },
            ],
        ),
        ability(
            ActivationGuard::SourceLacksKeyword(Keywords::DEFENDER),
            &[
                Instruction::SetColors {
                    subject: Subject::Source,
                    colors: ColorValue::Fixed(2),
                    duration: AnimationDuration::Permanent,
                },
                Instruction::SetBaseStatsPermanent {
                    subject: Subject::Source,
                    power: Some(5),
                    toughness: Some(4),
                },
            ],
        ),
        ability(
            ActivationGuard::OncePerIncarnation(&ActivationGuard::SourceHasColor(
                ChoiceColor::Blue,
            )),
            &[Instruction::Draw(PlayerSet::Controller, 3)],
        ),
    ],
    ..CardRules::EMPTY
};

fn activate(card: CardId, ability: u16) -> Action {
    Action::Activate {
        card,
        ability,
        payment: [0; 6],
        counter_payment: Counters::default(),
        target: None,
    }
}

#[test]
fn guards_follow_layered_characteristics_and_once_means_this_incarnation() {
    let card = Card::from_name("Gingerbrute").unwrap();
    let _rules = fixture_rules::activate(&[(card, &RULES)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, card, Zone::Battlefield);
    reject(&mut game, activate(source, 1));
    reject(&mut game, activate(source, 2));
    act(&mut game, activate(source, 0));
    assert!(game.keywords(source).contains(Keywords::DEFENDER));
    settle(&mut game);
    assert!(!game.keywords(source).contains(Keywords::DEFENDER));
    assert!(game.keywords(source).contains(Keywords::CANT_BE_BLOCKED));
    act(&mut game, activate(source, 1));
    settle(&mut game);
    assert_eq!(game.object_view(source).colors, 2);
    assert_eq!(
        (game.stats(source).power, game.stats(source).toughness),
        (5, 4)
    );
    let before = game.state.players[p.index()].library.len();
    act(&mut game, activate(source, 2));
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].library.len(), before - 3);
    reject(&mut game, activate(source, 2));
    game.begin_step(Step::Cleanup);
    assert_eq!(
        (game.stats(source).power, game.stats(source).toughness),
        (5, 4)
    );
    assert!(!game.keywords(source).contains(Keywords::DEFENDER));
    game.move_object(source, Zone::Exile);
    game.move_object(source, Zone::Battlefield);
    assert!(game.keywords(source).contains(Keywords::DEFENDER));
    assert!(!game.keywords(source).contains(Keywords::CANT_BE_BLOCKED));
    assert_eq!(game.object_view(source).colors, 0);
    assert_eq!(
        (game.stats(source).power, game.stats(source).toughness),
        (3, 2)
    );
    game.state.pending = Pending::Priority;
    game.state.priority = p;
    game.set_color_effects(&[source], 2, AnimationDuration::Permanent);
    act(&mut game, activate(source, 2));
    settle(&mut game);
}
