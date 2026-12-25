Un ensemble répond à « l'ai-je déjà vu ? » sans relire la liste. On passe de vingt milliards de comparaisons à 200 000 questions.

`with_capacity` réserve la place d'avance. C'est une petite économie : retirez-la, le test reste presque aussi rapide. La méthode a fait l'essentiel.

Le prix à payer est la mémoire, car l'ensemble garde une copie de chaque nombre. Accélérer, c'est souvent échanger de la place contre du temps.
